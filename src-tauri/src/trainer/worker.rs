use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::cheats::CHEAT_SPECS;
use super::memory::{is_process_elevated, MemoryEngine, TARGET_PROCESS_NAME};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CheatStateDto {
    pub key: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub hotkey: String,
    pub note: Option<String>,
    pub active: bool,
    pub target_addr: Option<String>,
    pub cave_addr: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrainerSnapshot {
    pub connected: bool,
    pub process_name: String,
    pub pid: Option<u32>,
    pub base_address: Option<String>,
    pub is_elevated: bool,
    pub status_text: String,
    pub cheats: Vec<CheatStateDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub ok: bool,
    pub active: bool,
    pub message: String,
    pub snapshot: TrainerSnapshot,
}

enum WorkerCmd {
    GetSnapshot(Sender<TrainerSnapshot>),
    ToggleCheat {
        key: String,
        reply: Sender<ActionResult>,
    },
    DisableAll(Sender<ActionResult>),
    Rescan(Sender<TrainerSnapshot>),
    Shutdown(Sender<()>),
}

pub struct TrainerHandle {
    tx: Sender<WorkerCmd>,
    join_handle: Option<JoinHandle<()>>,
}

impl TrainerHandle {
    pub fn spawn(app: AppHandle) -> Self {
        let (tx, rx) = mpsc::channel::<WorkerCmd>();

        let join_handle = thread::Builder::new()
            .name("dw6-memory-worker".to_string())
            .spawn(move || {
                let is_elevated = is_process_elevated();
                let mut engine = MemoryEngine::new();
                let mut last_status = initial_status(is_elevated);
                let _ = engine.try_attach();
                let mut last_snapshot = build_snapshot(&engine, is_elevated, &last_status);

                loop {
                    let poll_interval = if engine.is_connected() {
                        Duration::from_millis(2500)
                    } else {
                        Duration::from_millis(1500)
                    };

                    match rx.recv_timeout(poll_interval) {
                        Ok(WorkerCmd::GetSnapshot(reply)) => {
                            let snap = build_snapshot(&engine, is_elevated, &last_status);
                            let _ = reply.send(snap);
                        }
                        Ok(WorkerCmd::Rescan(reply)) => {
                            match engine.try_attach() {
                                Ok(true) => {
                                    last_status = format!(
                                        "Attached to {} (PID {})",
                                        TARGET_PROCESS_NAME,
                                        engine.pid.unwrap_or_default()
                                    );
                                }
                                Ok(false) => {
                                    last_status =
                                        format!("Waiting for {TARGET_PROCESS_NAME} to launch");
                                }
                                Err(err) => {
                                    last_status = err;
                                }
                            }
                            let snap = build_snapshot(&engine, is_elevated, &last_status);
                            emit_if_changed(&app, &mut last_snapshot, &snap);
                            let _ = reply.send(snap);
                        }
                        Ok(WorkerCmd::ToggleCheat { key, reply }) => {
                            let result = match engine.toggle_cheat(&key) {
                                Ok((active, msg)) => {
                                    last_status = msg.clone();
                                    let snap = build_snapshot(&engine, is_elevated, &last_status);
                                    emit_if_changed(&app, &mut last_snapshot, &snap);
                                    ActionResult {
                                        ok: true,
                                        active,
                                        message: msg,
                                        snapshot: snap,
                                    }
                                }
                                Err(err) => {
                                    last_status = err.clone();
                                    let snap = build_snapshot(&engine, is_elevated, &last_status);
                                    emit_if_changed(&app, &mut last_snapshot, &snap);
                                    ActionResult {
                                        ok: false,
                                        active: engine.injections.contains_key(&key),
                                        message: err,
                                        snapshot: snap,
                                    }
                                }
                            };
                            let _ = reply.send(result);
                        }
                        Ok(WorkerCmd::DisableAll(reply)) => {
                            let count = engine.disable_all();
                            last_status = if count > 0 {
                                format!("Disabled {count} active code cave(s)")
                            } else {
                                "No active cheats to disable".to_string()
                            };
                            let snap = build_snapshot(&engine, is_elevated, &last_status);
                            emit_if_changed(&app, &mut last_snapshot, &snap);
                            let _ = reply.send(ActionResult {
                                ok: true,
                                active: false,
                                message: last_status.clone(),
                                snapshot: snap,
                            });
                        }
                        Ok(WorkerCmd::Shutdown(ack)) => {
                            engine.cleanup_all();
                            let _ = ack.send(());
                            break;
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            let was_connected = engine.is_connected();
                            if was_connected {
                                if !engine.verify_alive() {
                                    last_status = format!(
                                        "{TARGET_PROCESS_NAME} exited — waiting for game"
                                    );
                                }
                            } else if let Ok(true) = engine.try_attach() {
                                last_status = format!(
                                    "Attached to {} (PID {})",
                                    TARGET_PROCESS_NAME,
                                    engine.pid.unwrap_or_default()
                                );
                            }

                            let snap = build_snapshot(&engine, is_elevated, &last_status);
                            emit_if_changed(&app, &mut last_snapshot, &snap);
                        }
                        Err(RecvTimeoutError::Disconnected) => {
                            engine.cleanup_all();
                            break;
                        }
                    }
                }
            })
            .expect("failed to spawn dw6-memory-worker thread");

        Self {
            tx,
            join_handle: Some(join_handle),
        }
    }

    pub fn get_snapshot(&self) -> Result<TrainerSnapshot, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(WorkerCmd::GetSnapshot(reply_tx))
            .map_err(|_| "Worker thread unavailable".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "Worker thread dropped reply".to_string())
    }

    pub fn rescan(&self) -> Result<TrainerSnapshot, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(WorkerCmd::Rescan(reply_tx))
            .map_err(|_| "Worker thread unavailable".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "Worker thread dropped reply".to_string())
    }

    pub fn toggle_cheat(&self, key: String) -> Result<ActionResult, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(WorkerCmd::ToggleCheat {
                key,
                reply: reply_tx,
            })
            .map_err(|_| "Worker thread unavailable".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "Worker thread dropped reply".to_string())
    }

    pub fn disable_all(&self) -> Result<ActionResult, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(WorkerCmd::DisableAll(reply_tx))
            .map_err(|_| "Worker thread unavailable".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "Worker thread dropped reply".to_string())
    }

    pub fn shutdown(&mut self) {
        if let Some(handle) = self.join_handle.take() {
            let (ack_tx, ack_rx) = mpsc::channel();
            if self.tx.send(WorkerCmd::Shutdown(ack_tx)).is_ok() {
                let _ = ack_rx.recv_timeout(Duration::from_millis(800));
            }
            let _ = handle.join();
        }
    }
}

fn initial_status(is_elevated: bool) -> String {
    if is_elevated {
        format!("Ready — waiting for {TARGET_PROCESS_NAME}")
    } else {
        "Not elevated — run as Administrator to patch memory".to_string()
    }
}

fn build_snapshot(
    engine: &MemoryEngine,
    is_elevated: bool,
    status_text: &str,
) -> TrainerSnapshot {
    let cheats = CHEAT_SPECS
        .iter()
        .map(|spec| {
            let injection = engine.injections.get(spec.key);
            CheatStateDto {
                key: spec.key.to_string(),
                name: spec.name.to_string(),
                description: spec.description.to_string(),
                category: spec.category.to_string(),
                hotkey: spec.hotkey.to_string(),
                note: spec.note.map(str::to_string),
                active: injection.is_some(),
                target_addr: injection.map(|r| format!("0x{:08X}", r.target_addr)),
                cave_addr: injection.map(|r| format!("0x{:08X}", r.cave_addr)),
            }
        })
        .collect();

    TrainerSnapshot {
        connected: engine.is_connected(),
        process_name: TARGET_PROCESS_NAME.to_string(),
        pid: engine.pid,
        base_address: engine.base_address.map(|a| format!("0x{a:08X}")),
        is_elevated,
        status_text: status_text.to_string(),
        cheats,
    }
}

fn emit_if_changed(
    app: &AppHandle,
    previous: &mut TrainerSnapshot,
    current: &TrainerSnapshot,
) {
    if previous != current {
        *previous = current.clone();
        let _ = app.emit("trainer://snapshot", current);
    }
}

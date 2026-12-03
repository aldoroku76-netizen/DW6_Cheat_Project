import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ChevronDown, ChevronUp, Cpu, PowerOff, RefreshCw } from "lucide-react";

import { Titlebar } from "./components/Titlebar";
import { CheatRow } from "./components/CheatRow";
import { CircularOverlay } from "./components/CircularOverlay";
import {
  MemoryBridgeRig,
  type CheatStateDto,
} from "./components/anatomy/MemoryBridgeRig";
import { useScopedLenis } from "./hooks/useScopedLenis";

interface TrainerSnapshot {
  connected: boolean;
  processName: string;
  pid: number | null;
  baseAddress: string | null;
  isElevated: boolean;
  statusText: string;
  cheats: CheatStateDto[];
}

interface ActionResult {
  ok: boolean;
  active: boolean;
  message: string;
  snapshot: TrainerSnapshot;
}

const FALLBACK_SNAPSHOT: TrainerSnapshot = {
  connected: false,
  processName: "DW6_WIN.exe",
  pid: null,
  baseAddress: null,
  isElevated: true,
  statusText: "Ready — waiting for DW6_WIN.exe",
  cheats: [
    {
      key: "hp",
      name: "Infinite Health (HP)",
      description: "Syncs current HP to max before damage check",
      category: "combat",
      hotkey: "F1",
      note: null,
      active: false,
      targetAddr: null,
      caveAddr: null,
    },
    {
      key: "musou",
      name: "Infinite Musou",
      description: "Locks active Musou gauge to maximum capacity",
      category: "combat",
      hotkey: "F2",
      note: null,
      active: false,
      targetAddr: null,
      caveAddr: null,
    },
    {
      key: "renbu",
      name: "Full Renbu Gauge",
      description: "Pins Renbu gauge at 1000.0 float for continuous combos",
      category: "combat",
      hotkey: "F3",
      note: "Hit an enemy once after enabling (needs rank)",
      active: false,
      targetAddr: null,
      caveAddr: null,
    },
    {
      key: "level",
      name: "Instant Max Level / EXP",
      description: "Writes 99,999 EXP on next experience update",
      category: "progression",
      hotkey: "F4",
      note: null,
      active: false,
      targetAddr: null,
      caveAddr: null,
    },
    {
      key: "weapon",
      name: "Max Highlighted Weapon",
      description: "Sets Atk 100, Ice element, and all 5 weapon effects",
      category: "progression",
      hotkey: "F5",
      note: "Highlight a weapon in Armory to apply",
      active: false,
      targetAddr: null,
      caveAddr: null,
    },
    {
      key: "horse",
      name: "Max Highlighted Horse",
      description: "Maxes EXP, Speed/Jump/Power/Charge/Stamina, and skills",
      category: "progression",
      hotkey: "F6",
      note: "Highlight a horse in Stable to apply",
      active: false,
      targetAddr: null,
      caveAddr: null,
    },
  ],
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function App() {
  const [snapshot, setSnapshot] = useState<TrainerSnapshot>(FALLBACK_SNAPSHOT);
  const [theme, setTheme] = useState<"light" | "dark">(() => {
    const saved = localStorage.getItem("dw6-theme");
    return saved === "dark" ? "dark" : "light";
  });
  const [pinned, setPinned] = useState(false);
  const [overlayMode, setOverlayMode] = useState(false);
  const [showBridge, setShowBridge] = useState(false);
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string>(
    "Ready — waiting for DW6_WIN.exe"
  );
  const [statusError, setStatusError] = useState(false);

  const { wrapperRef, contentRef } = useScopedLenis({ enabled: !overlayMode });

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("dw6-theme", theme);
  }, [theme]);

  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }

    let cancelled = false;

    invoke<TrainerSnapshot>("get_snapshot")
      .then((snap) => {
        if (!cancelled) {
          setSnapshot(snap);
          setStatusMessage(snap.statusText);
          setStatusError(false);
        }
      })
      .catch((err) => {
        if (!cancelled) {
          setStatusMessage(String(err));
          setStatusError(true);
        }
      });

    const unlistenPromises = [
      listen<TrainerSnapshot>("trainer://snapshot", (event) => {
        setSnapshot(event.payload);
        setStatusMessage(event.payload.statusText);
        setStatusError(false);
      }),
      listen<ActionResult>("trainer://action", (event) => {
        setSnapshot(event.payload.snapshot);
        setStatusMessage(event.payload.message);
        setStatusError(!event.payload.ok);
      }),
      listen<boolean>("trainer://overlay-mode", (event) => {
        setOverlayMode(event.payload);
      }),
    ];

    return () => {
      cancelled = true;
      for (const p of unlistenPromises) {
        p.then((unlisten) => unlisten()).catch(() => {});
      }
    };
  }, []);

  const handleTogglePin = useCallback(async () => {
    const next = !pinned;
    setPinned(next);
    if (isTauriRuntime()) {
      try {
        await getCurrentWindow().setAlwaysOnTop(next);
      } catch {
        setPinned(!next);
      }
    }
  }, [pinned]);

  const handleSetOverlay = useCallback(async (compact: boolean) => {
    if (isTauriRuntime()) {
      try {
        const applied = await invoke<boolean>("set_overlay_mode", { compact });
        setOverlayMode(applied);
      } catch (err) {
        setStatusMessage(String(err));
        setStatusError(true);
      }
    } else {
      setOverlayMode(compact);
    }
  }, []);

  const handleRescan = useCallback(async () => {
    if (!isTauriRuntime()) {
      return;
    }
    try {
      const snap = await invoke<TrainerSnapshot>("force_rescan_process");
      setSnapshot(snap);
      setStatusMessage(snap.statusText);
      setStatusError(false);
    } catch (err) {
      setStatusMessage(String(err));
      setStatusError(true);
    }
  }, []);

  const handleToggleCheat = useCallback(async (key: string) => {
    if (!isTauriRuntime()) {
      setSnapshot((prev) => ({
        ...prev,
        cheats: prev.cheats.map((c) =>
          c.key === key ? { ...c, active: !c.active } : c
        ),
      }));
      return;
    }

    setBusyKey(key);
    try {
      const res = await invoke<ActionResult>("toggle_cheat", { key });
      setSnapshot(res.snapshot);
      setStatusMessage(res.message);
      setStatusError(!res.ok);
    } catch (err) {
      setStatusMessage(String(err));
      setStatusError(true);
    } finally {
      setBusyKey(null);
    }
  }, []);

  const handleDisableAll = useCallback(async () => {
    if (!isTauriRuntime()) {
      setSnapshot((prev) => ({
        ...prev,
        cheats: prev.cheats.map((c) => ({ ...c, active: false })),
      }));
      return;
    }

    try {
      const res = await invoke<ActionResult>("disable_all_cheats");
      setSnapshot(res.snapshot);
      setStatusMessage(res.message);
      setStatusError(!res.ok);
    } catch (err) {
      setStatusMessage(String(err));
      setStatusError(true);
    }
  }, []);

  const combatCheats = useMemo(
    () => snapshot.cheats.filter((c) => c.category === "combat"),
    [snapshot.cheats]
  );
  const progressionCheats = useMemo(
    () => snapshot.cheats.filter((c) => c.category === "progression"),
    [snapshot.cheats]
  );
  const activeCount = useMemo(
    () => snapshot.cheats.filter((c) => c.active).length,
    [snapshot.cheats]
  );

  if (overlayMode) {
    return (
      <CircularOverlay
        connected={snapshot.connected}
        cheats={snapshot.cheats}
        onExpand={() => handleSetOverlay(false)}
      />
    );
  }

  return (
    <div className="launcher-shell">
      <Titlebar
        theme={theme}
        pinned={pinned}
        onToggleTheme={() => setTheme((t) => (t === "light" ? "dark" : "light"))}
        onTogglePin={handleTogglePin}
        onEnterOverlay={() => handleSetOverlay(true)}
      />

      <main ref={wrapperRef} className="launcher-scroll-wrapper">
        <div ref={contentRef} className="launcher-scroll-content">
          <section className="status-card" aria-label="Game process status">
            <div className="status-main">
              <span
                className={`status-dot ${snapshot.connected ? "status-dot--connected" : ""}`}
                aria-hidden="true"
              />
              <div className="status-meta">
                <div className="status-title-row">
                  <span className="status-label">
                    {snapshot.connected ? "Connected" : "Waiting for game"}
                  </span>
                  <span
                    className={`admin-tag ${snapshot.isElevated ? "" : "admin-tag--warn"}`}
                  >
                    {snapshot.isElevated ? "Admin" : "Standard"}
                  </span>
                </div>
                <span className="status-detail tabular">
                  {snapshot.connected
                    ? `${snapshot.processName} · PID ${snapshot.pid} · ${snapshot.baseAddress}`
                    : `Target: ${snapshot.processName}`}
                </span>
              </div>
            </div>

            <button
              type="button"
              className="rescan-btn"
              onClick={handleRescan}
              title="Scan for DW6_WIN.exe now"
            >
              <RefreshCw size={13} strokeWidth={1.6} />
              <span>Attach</span>
            </button>
          </section>

          <section className="cheat-section" aria-label="Combat cheats">
            <div className="section-header">
              <span className="section-title">Combat</span>
              <span className="section-count tabular">
                {combatCheats.filter((c) => c.active).length}/{combatCheats.length}
              </span>
            </div>
            <div className="cheat-list">
              {combatCheats.map((cheat) => (
                <CheatRow
                  key={cheat.key}
                  cheat={cheat}
                  disabled={busyKey === cheat.key}
                  onToggle={handleToggleCheat}
                />
              ))}
            </div>
          </section>

          <section className="cheat-section" aria-label="Progression cheats">
            <div className="section-header">
              <span className="section-title">Progression and gear</span>
              <span className="section-count tabular">
                {progressionCheats.filter((c) => c.active).length}/
                {progressionCheats.length}
              </span>
            </div>
            <div className="cheat-list">
              {progressionCheats.map((cheat) => (
                <CheatRow
                  key={cheat.key}
                  cheat={cheat}
                  disabled={busyKey === cheat.key}
                  onToggle={handleToggleCheat}
                />
              ))}
            </div>
          </section>

          <section className="anatomy-panel" aria-label="Engine bridge diagram">
            <button
              type="button"
              className="anatomy-toggle"
              aria-expanded={showBridge}
              onClick={() => setShowBridge((v) => !v)}
            >
              <span className="anatomy-toggle-left">
                <Cpu size={15} strokeWidth={1.5} />
                <span>Engine bridge</span>
              </span>
              {showBridge ? (
                <ChevronUp size={15} strokeWidth={1.5} />
              ) : (
                <ChevronDown size={15} strokeWidth={1.5} />
              )}
            </button>

            {showBridge && (
              <MemoryBridgeRig
                connected={snapshot.connected}
                pid={snapshot.pid}
                cheats={snapshot.cheats}
                onToggleCheat={handleToggleCheat}
              />
            )}
          </section>
        </div>
      </main>

      <footer className="launcher-footer">
        <span
          role="status"
          aria-live="polite"
          className={`footer-status ${statusError ? "footer-status--error" : ""}`}
          title={statusMessage}
        >
          {statusMessage}
        </span>

        <div className="footer-actions">
          <span className="credit-text">Timotius R.</span>
          <button
            type="button"
            className="disable-all-btn"
            disabled={activeCount === 0}
            onClick={handleDisableAll}
            title="Restore all patched bytes (F9)"
          >
            <PowerOff size={12} strokeWidth={1.6} />
            <span>Off</span>
            <kbd className="tabular">F9</kbd>
          </button>
        </div>
      </footer>
    </div>
  );
}

export default App;

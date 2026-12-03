import { useMemo } from "react";
import { extrudeBox, projectIso } from "./isoEngine";

export interface CheatStateDto {
  key: string;
  name: string;
  description: string;
  category: string;
  hotkey: string;
  note: string | null;
  active: boolean;
  targetAddr: string | null;
  caveAddr: string | null;
}

interface MemoryBridgeRigProps {
  connected: boolean;
  pid: number | null;
  cheats: CheatStateDto[];
  onToggleCheat: (key: string) => void;
}

/**
 * Interactive isometric benchtop Memory Bridge instrument (wheresryan22/anatomy).
 * Maps UI Deck -> Rust Worker Rail -> 6 live Code-Cave Plungers 1:1 to trainer state.
 */
export function MemoryBridgeRig({
  connected,
  pid,
  cheats,
  onToggleCheat,
}: MemoryBridgeRigProps) {
  const activeCount = cheats.filter((c) => c.active).length;

  const geometry = useMemo(() => {
    const basePlate = extrudeBox(-128, -58, 0, 256, 116, 8);
    const leftDeck = extrudeBox(-114, -42, 8, 56, 84, 18);
    const centerBridge = extrudeBox(-46, -22, 8, 74, 44, 14);
    const workerBus = extrudeBox(-40, -10, 22, 62, 20, 6);
    const rightBank = extrudeBox(40, -44, 8, 74, 88, 16);

    const screwCorners = [
      projectIso({ x: -120, y: -50, z: 8 }),
      projectIso({ x: 120, y: -50, z: 8 }),
      projectIso({ x: -120, y: 50, z: 8 }),
      projectIso({ x: 120, y: 50, z: 8 }),
    ];

    const traceAStart = projectIso({ x: -58, y: 0, z: 22 });
    const traceAEnd = projectIso({ x: -46, y: 0, z: 22 });
    const traceBStart = projectIso({ x: 28, y: 0, z: 22 });
    const traceBEnd = projectIso({ x: 40, y: 0, z: 22 });

    // 2x3 plunger array on right bank
    const plungers = cheats.map((cheat, idx) => {
      const col = idx % 2;
      const row = Math.floor(idx / 2);
      const px = 48 + col * 30;
      const py = -34 + row * 26;
      const collar = extrudeBox(px - 2, py - 2, 24, 20, 18, 4);
      const travel = cheat.active ? 5 : 13;
      const stem = extrudeBox(px + 2, py + 2, 28, 12, 10, travel);
      return {
        cheat,
        collar,
        stem,
      };
    });

    return {
      basePlate,
      leftDeck,
      centerBridge,
      workerBus,
      rightBank,
      screwCorners,
      traceAStart,
      traceAEnd,
      traceBStart,
      traceBEnd,
      plungers,
    };
  }, [cheats]);

  return (
    <div className="anatomy-body" data-lenis-prevent>
      <div className="anatomy-card-meta">
        <span>Fig 1 · Memory Bridge</span>
        <span className="tabular">
          {connected ? `PID ${pid ?? "-"}` : "Standby"} · {activeCount}/6 caves
        </span>
      </div>

      <svg
        className="anatomy-svg"
        viewBox="0 0 368 186"
        role="img"
        aria-label="Isometric memory bridge instrument showing 6 code cave plungers"
      >
        {/* Base plate */}
        <polygon
          points={geometry.basePlate.left}
          fill="var(--iso-left)"
          stroke="var(--iso-ink)"
          strokeWidth="0.9"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.basePlate.right}
          fill="var(--iso-right)"
          stroke="var(--iso-ink)"
          strokeWidth="0.9"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.basePlate.top}
          fill="var(--iso-top)"
          stroke="var(--iso-ink)"
          strokeWidth="0.9"
          strokeLinejoin="round"
        />

        {/* Corner mounting screws */}
        {geometry.screwCorners.map((pt, i) => (
          <circle
            key={i}
            cx={pt.x}
            cy={pt.y}
            r="1.8"
            fill="var(--iso-groove)"
            stroke="var(--iso-ink)"
            strokeWidth="0.6"
          />
        ))}

        {/* Left block: UI Deck */}
        <polygon
          points={geometry.leftDeck.left}
          fill="var(--iso-left)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.leftDeck.right}
          fill="var(--iso-right)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.leftDeck.top}
          fill="var(--iso-top)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />

        {/* Center block: Rust Worker Rail */}
        <polygon
          points={geometry.centerBridge.left}
          fill="var(--iso-left)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.centerBridge.right}
          fill="var(--iso-right)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.centerBridge.top}
          fill="var(--iso-top)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />

        {/* IPC bus trace lines */}
        <line
          x1={geometry.traceAStart.x}
          y1={geometry.traceAStart.y}
          x2={geometry.traceAEnd.x}
          y2={geometry.traceAEnd.y}
          stroke={connected ? "var(--iso-lit)" : "var(--iso-groove)"}
          strokeWidth="1.6"
        />
        <line
          x1={geometry.traceBStart.x}
          y1={geometry.traceBStart.y}
          x2={geometry.traceBEnd.x}
          y2={geometry.traceBEnd.y}
          stroke={activeCount > 0 ? "var(--iso-lit)" : "var(--iso-groove)"}
          strokeWidth="1.6"
        />

        {/* Worker rail status bar */}
        <polygon
          points={geometry.workerBus.left}
          fill="var(--iso-left)"
          stroke="var(--iso-ink)"
          strokeWidth="0.8"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.workerBus.right}
          fill="var(--iso-right)"
          stroke="var(--iso-ink)"
          strokeWidth="0.8"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.workerBus.top}
          fill={connected ? "var(--iso-lit)" : "var(--iso-groove)"}
          stroke="var(--iso-ink)"
          strokeWidth="0.8"
          strokeLinejoin="round"
        />

        {/* Right block: Code-Cave Plunger Bank */}
        <polygon
          points={geometry.rightBank.left}
          fill="var(--iso-left)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.rightBank.right}
          fill="var(--iso-right)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />
        <polygon
          points={geometry.rightBank.top}
          fill="var(--iso-top)"
          stroke="var(--iso-ink)"
          strokeWidth="0.85"
          strokeLinejoin="round"
        />

        {/* 6 Interactive Code-Cave Plungers */}
        {geometry.plungers.map(({ cheat, collar, stem }) => (
          <g
            key={cheat.key}
            role="button"
            tabIndex={0}
            aria-label={`Toggle ${cheat.name}`}
            style={{ cursor: "pointer" }}
            onClick={() => onToggleCheat(cheat.key)}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                onToggleCheat(cheat.key);
              }
            }}
          >
            <title>{`${cheat.name} (${cheat.hotkey}): ${cheat.active ? cheat.caveAddr ?? "ON" : "OFF"}`}</title>
            <polygon
              points={collar.left}
              fill="var(--iso-left)"
              stroke="var(--iso-ink)"
              strokeWidth="0.7"
              strokeLinejoin="round"
            />
            <polygon
              points={collar.right}
              fill="var(--iso-right)"
              stroke="var(--iso-ink)"
              strokeWidth="0.7"
              strokeLinejoin="round"
            />
            <polygon
              points={collar.top}
              fill="var(--iso-groove)"
              stroke="var(--iso-ink)"
              strokeWidth="0.7"
              strokeLinejoin="round"
            />
            <polygon
              points={stem.left}
              fill="var(--iso-left)"
              stroke="var(--iso-ink)"
              strokeWidth="0.75"
              strokeLinejoin="round"
            />
            <polygon
              points={stem.right}
              fill="var(--iso-right)"
              stroke="var(--iso-ink)"
              strokeWidth="0.75"
              strokeLinejoin="round"
            />
            <polygon
              points={stem.top}
              fill={cheat.active ? "var(--iso-lit)" : "var(--iso-accent)"}
              stroke="var(--iso-ink)"
              strokeWidth="0.75"
              strokeLinejoin="round"
            />
          </g>
        ))}
      </svg>

      <div className="anatomy-footer">
        <span>Click any plunger to toggle patch</span>
        <span className="tabular">
          {cheats.find((c) => c.active)?.caveAddr ?? "0x00000000"}
        </span>
      </div>
    </div>
  );
}

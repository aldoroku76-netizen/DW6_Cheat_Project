import { Maximize2 } from "lucide-react";
import type { CheatStateDto } from "./anatomy/MemoryBridgeRig";
import { LogoMark } from "./LogoMark";

interface CircularOverlayProps {
  connected: boolean;
  cheats: CheatStateDto[];
  onExpand: () => void;
}

/**
 * Compact 64x64 floating circular medallion centered inside the 72x72 transparent window.
 * Drag anywhere via data-tauri-drag-region; double-click or press F8 to expand.
 */
export function CircularOverlay({
  connected,
  cheats,
  onExpand,
}: CircularOverlayProps) {
  const activeCount = cheats.filter((c) => c.active).length;
  const radius = 29;
  const circumference = 2 * Math.PI * radius;
  const segmentGap = 4;
  const segmentLen = circumference / 6 - segmentGap;

  return (
    <div className="overlay-viewport">
      <div
        className="overlay-medallion"
        data-tauri-drag-region
        onDoubleClick={onExpand}
        title={`DW6 Trainer · ${connected ? "Connected" : "Waiting"} · ${activeCount}/6 active · Double-click or F8 to expand`}
      >
        <svg className="overlay-ring" viewBox="0 0 64 64" aria-hidden="true">
          {cheats.slice(0, 6).map((cheat, idx) => {
            const angle = idx * 60 - 90;
            return (
              <circle
                key={cheat.key}
                cx="32"
                cy="32"
                r={radius}
                fill="none"
                stroke={cheat.active ? "var(--status-active)" : "var(--border-hairline)"}
                strokeWidth="2.5"
                strokeLinecap="round"
                strokeDasharray={`${segmentLen} ${circumference}`}
                transform={`rotate(${angle} 32 32)`}
              />
            );
          })}
        </svg>

        <LogoMark className="overlay-logo" />

        <span
          className={`overlay-conn-dot ${connected ? "overlay-conn-dot--connected" : ""}`}
          aria-hidden="true"
        />

        <button
          type="button"
          className="overlay-expand-btn"
          onClick={(e) => {
            e.stopPropagation();
            onExpand();
          }}
          title="Expand launcher (F8)"
          aria-label="Expand trainer launcher"
        >
          <Maximize2 size={10} strokeWidth={1.75} />
        </button>
      </div>
    </div>
  );
}

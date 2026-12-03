import {
  Flame,
  HeartPulse,
  Shield,
  Sparkles,
  Sword,
  Zap,
} from "lucide-react";
import type { CheatStateDto } from "./anatomy/MemoryBridgeRig";

interface CheatRowProps {
  cheat: CheatStateDto;
  disabled: boolean;
  onToggle: (key: string) => void;
}

function CheatIcon({ cheatKey }: { cheatKey: string }) {
  switch (cheatKey) {
    case "hp":
      return <HeartPulse size={16} strokeWidth={1.5} />;
    case "musou":
      return <Zap size={16} strokeWidth={1.5} />;
    case "renbu":
      return <Flame size={16} strokeWidth={1.5} />;
    case "level":
      return <Sparkles size={16} strokeWidth={1.5} />;
    case "weapon":
      return <Sword size={16} strokeWidth={1.5} />;
    case "horse":
    default:
      return <Shield size={16} strokeWidth={1.5} />;
  }
}

export function CheatRow({ cheat, disabled, onToggle }: CheatRowProps) {
  const subtitle = cheat.active && cheat.targetAddr
    ? `Patched @ ${cheat.targetAddr}`
    : cheat.note ?? cheat.description;

  return (
    <div
      className={`cheat-row ${cheat.active ? "cheat-row--active" : ""}`}
      title={cheat.note ? `${cheat.description} — ${cheat.note}` : cheat.description}
    >
      <div className="cheat-left">
        <div className="cheat-icon-box" aria-hidden="true">
          <CheatIcon cheatKey={cheat.key} />
        </div>
        <div className="cheat-copy">
          <div className="cheat-name-line">
            <span className="cheat-name">{cheat.name}</span>
          </div>
          <span className={`cheat-sub ${cheat.active ? "tabular" : ""}`}>
            {subtitle}
          </span>
        </div>
      </div>

      <div className="cheat-right">
        <kbd className="keycap tabular">{cheat.hotkey}</kbd>
        <button
          type="button"
          role="switch"
          aria-checked={cheat.active}
          aria-label={`Toggle ${cheat.name}`}
          className="switch-btn"
          disabled={disabled}
          onClick={() => onToggle(cheat.key)}
        >
          <span className="switch-thumb" />
        </button>
      </div>
    </div>
  );
}

import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  CircleDot,
  Minus,
  Moon,
  Pin,
  Sun,
  X,
} from "lucide-react";
import { LogoMark } from "./LogoMark";

interface TitlebarProps {
  theme: "light" | "dark";
  pinned: boolean;
  onToggleTheme: () => void;
  onTogglePin: () => void;
  onEnterOverlay: () => void;
}

export function Titlebar({
  theme,
  pinned,
  onToggleTheme,
  onTogglePin,
  onEnterOverlay,
}: TitlebarProps) {
  const handleMinimize = async () => {
    try {
      await getCurrentWindow().minimize();
    } catch {
      // No-op in non-Tauri preview
    }
  };

  const handleClose = async () => {
    try {
      await getCurrentWindow().close();
    } catch {
      // No-op in non-Tauri preview
    }
  };

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="titlebar-brand">
        <LogoMark className="brand-mark" />
        <div className="brand-text">
          <span className="brand-title">DW6 Trainer</span>
          <span className="brand-version tabular">v2.0.0</span>
        </div>
      </div>

      <div className="titlebar-actions">
        <button
          type="button"
          className="win-btn"
          onClick={onToggleTheme}
          title={theme === "light" ? "Switch to dark theme" : "Switch to parchment theme"}
          aria-label="Toggle color theme"
        >
          {theme === "light" ? (
            <Moon size={16} strokeWidth={1.5} />
          ) : (
            <Sun size={16} strokeWidth={1.5} />
          )}
        </button>

        <button
          type="button"
          className="win-btn"
          aria-pressed={pinned}
          onClick={onTogglePin}
          title={pinned ? "Unpin from top" : "Pin always on top"}
          aria-label="Pin always on top"
        >
          <Pin size={16} strokeWidth={1.5} />
        </button>

        <button
          type="button"
          className="win-btn"
          onClick={onEnterOverlay}
          title="Compact circular overlay (F8)"
          aria-label="Switch to floating circular overlay"
        >
          <CircleDot size={16} strokeWidth={1.5} />
        </button>

        <button
          type="button"
          className="win-btn"
          onClick={handleMinimize}
          title="Minimize"
          aria-label="Minimize window"
        >
          <Minus size={16} strokeWidth={1.5} />
        </button>

        <button
          type="button"
          className="win-btn win-btn--close"
          onClick={handleClose}
          title="Close and restore game bytes"
          aria-label="Close trainer"
        >
          <X size={16} strokeWidth={1.5} />
        </button>
      </div>
    </header>
  );
}

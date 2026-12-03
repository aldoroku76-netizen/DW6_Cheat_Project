# Design System: DW6 Trainer (v2.0.0)

## Pipeline & References
1. **Design System (`nextlevelbuilder/ui-ux-pro-max-skill`)**: Dual-theme warm utility tokens with >=4.5:1 text contrast, semantic active/warning/error states, and dense 8/10 control cadence.
2. **Layout & Motion (`Motionsites-AI/claude-skill`)**: Frameless desktop launcher (`420x620`) + compact floating circular overlay (`72x72` viewport / `64x64` medallion), `cubic-bezier(0.22, 1, 0.36, 1)` easing, `prefers-reduced-motion` support.
3. **Smooth Scroll (`darkroomengineering/lenis`)**: Scoped `Lenis` instance + `lenis/dist/lenis.css` driving the launcher body scroll, paused/destroyed when collapsed to overlay or hidden.
4. **Interactive Isometric Illustration (`wheresryan22/anatomy`)**: Pure SVG isometric Memory Bridge instrument (UI Deck, Rust Worker Rail, 6-plunger Code-Cave Bank) with four-tone shading and live state binding.
5. **Anti-Slop Audit (`heydamir/unslop`)**: 4px grid, sentence-case labels, uniform 16px Lucide stroke-1.5 icons, zero emojis, zero neon glows or hue gradients, tabular monospace metrics.

## Color Ramps

| Token | Warm Parchment (Light, Default) | Warm Obsidian (Dark) |
|---|---|---|
| `--bg-app` | `#F5EFE6` | `#141311` |
| `--bg-surface` | `#FBF8F3` | `#1B1917` |
| `--bg-raised` | `#ECE3D6` | `#25221E` |
| `--border-hairline` | `rgba(34, 28, 22, 0.11)` | `rgba(239, 233, 222, 0.10)` |
| `--text-primary` | `#221C16` | `#EFE9DE` |
| `--text-secondary` | `#5C4E41` | `#ABA396` |
| `--text-muted` | `#726354` | `#878074` |
| `--accent` | `#9C5A34` | `#C77D52` |
| `--status-active` | `#356642` | `#5CA371` |
| `--status-warn` | `#9A5B06` | `#D99B38` |
| `--status-error` | `#B42318` | `#E05A5A` |

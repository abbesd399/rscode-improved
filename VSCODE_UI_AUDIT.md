# VS Code UI/UX Audit Log — 1:1 Specification for RSCode

**Source Configs Audited:**
- `c:\vscode-settings-json-main\custom-vscode.css` (1,337 lines)
- `c:\vscode-settings-json-main\settings.json` (802 lines, React Theme + `workbench.colorCustomizations`)
- `c:\vscode-settings-json-main\vscode-script.js` (112 lines, `#command-blur` Command Palette backdrop)
- `%APPDATA%\Code\User\settings.json` (diffed vs. repo copy: only MCP discovery/telemetry keys differ; all visual/editor settings identical)

**Target Repository:** `C:\Users\Jimou\Desktop\rscode-improved\rscode-main`

**Note on Blur/Sigma Conversion:** CSS `box-shadow` blur radius equals `2 × σ`, whereas GPUI `BoxShadow::blur_radius` is Gaussian sigma `σ` (half the CSS blur). All GPUI values below use the exact converted sigma.

---

## 1. Title Bar & Window Controls

### 1.1 Command Center Pill
- **CSS Selector:** `.monaco-workbench .part.titlebar > .titlebar-container > .titlebar-center > .window-title > .command-center .action-item.command-center-center`
- **Colors:**
  - Default BG: `rgba(203, 166, 247, 0.06)` (`0xcba6f70f`)
  - Default Border: `1px solid rgba(203, 166, 247, 0.14)` (`0xcba6f724`)
  - Default Text: `#cdd6f4`
  - Hover BG: `rgba(203, 166, 247, 0.13)` (`0xcba6f721`)
  - Hover Border: `1px solid rgba(203, 166, 247, 0.34)` (`0xcba6f757`)
  - Hover Text: `#f8fafc`
- **Geometry:** height `24px`, padding `0 18px`, border-radius `8px`, max-width `min(460px, 50vw)`, font-size `12.5px`, letter-spacing `0.4px`.
- **Glow / Elevation:** Hover `box-shadow: 0 0 12px rgba(203, 166, 247, 0.14)` → GPUI `offset(0, 0), blur_radius: px(6.), color: rgba(0xcba6f724)`.
- **Motion:** `transition: background-color 0.18s ease, border-color 0.18s ease, box-shadow 0.18s ease`.
- **Rust Mapping:** `native/crates/app/src/workbench.rs` (`command_center`, lines 1599–1635) — **Updated to exact 1:1.**

### 1.2 Settings Gear Icon (`Manage`)
- **CSS Selector:** `.monaco-workbench .part.titlebar .titlebar-right .action-toolbar-container .action-label:is(.codicon-settings-view-bar-icon, .codicon-settings-gear, .codicon-gear)`
- **Colors:** Default `#cba6f7`, Hover `#f5c2e7`, Hover pill BG `rgba(203, 166, 247, 0.12)`.
- **Geometry:** Base `16px`, Hover scale `1.1` → `17.6px`.
- **Motion:** `rotate(65deg) scale(1.1)`, duration `350ms` cubic ease-out (`cubic-bezier(0.16, 1, 0.3, 1)` approximated by `1 - (1 - t)^3`). Respects `self.is_motion_reduced()`.
- **Rust Mapping:** `native/crates/app/src/workbench.rs` (`manage-title`, lines 1801–1845) — **Updated `gear_size` 17.5 → 17.6.**

### 1.3 Window Controls (Minimize / Maximize / Close)
- **CSS Selector:** `.window-controls-container > .window-icon`
- **Colors:** Hover BG `rgba(203, 166, 247, 0.14)`; Close hover BG `rgba(243, 139, 168, 0.85)`, FG `#1e2029`.
- **Motion:** `transition: background-color 0.16s ease, color 0.16s ease`.
- **Rust Mapping:** `native/crates/app/src/workbench.rs` (window controls).

---

## 2. Editor Tabs & Action Bar

### 2.1 Active & Inactive Tab Pills
- **CSS Selector:** `.tabs-container > .tab` / `.tab.active`
- **Colors:**
  - Active BG: `linear-gradient(180deg, rgba(203, 166, 247, 0.16) 0%, #282c34 100%)` (composited top `#423f53` → bottom `#282c34`)
  - Active Border: `1px solid rgba(203, 166, 247, 0.36)` (`0xcba6f75c`)
  - Active Top Accent (`::after`): `linear-gradient(90deg, rgba(203, 166, 247, 0.35), #cba6f7 25%, #cba6f7 75%, rgba(203, 166, 247, 0.35))`, height `2px`, inset `left: 10px; right: 10px`, `border-radius: 0 0 2px 2px`
  - Active Label: `#f8fafc`, weight `500`
  - Inactive Hover BG: `rgba(203, 166, 247, 0.08)` (`0xcba6f714`), Border `rgba(203, 166, 247, 0.16)` (`0xcba6f729`)
- **Geometry:** Tab strip height `35px`, tab height `26px`, `border-radius: 8px`, padding `0 8px 0 10px`, margin-right `4px`, font-size `12.5px`.
- **Glow / Elevation:**
  - Outer: `0 0 10px rgba(203, 166, 247, 0.14)` → GPUI `blur_radius: px(5.), color: rgba(0xcba6f724)`
  - Inner top highlight: `inset 0 1px 0 rgba(255, 255, 255, 0.07)` → GPUI `offset(0, 1), blur_radius: px(0.), inset: true, color: rgba(0xffffff12)`
- **Rust Mapping:** `native/crates/app/src/workbench/editor_view.rs` (lines 1102–1160) — **Updated to exact 1:1 (including 3-segment flex `top_accent` matching the 4-stop CSS gradient).**

### 2.2 Green Run Code Button (`▶`)
- **CSS Selector:** `.editor-actions .action-label:is(.codicon-play, .codicon-debug-start, .codicon-play-circle)`
- **Colors:**
  - Default FG: `#a6e3a1`
  - Hover FG: `#b7f0b1`
  - Hover BG: `rgba(166, 227, 161, 0.14)` (`0xa6e3a124`)
- **Geometry:** `26×26px`, `border-radius: 8px`, base icon `16px`, hover scale `1.1` → `17.6px`.
- **Glow / Elevation:** Hover `box-shadow: 0 0 12px rgba(166, 227, 161, 0.26)` → GPUI `blur_radius: px(6.), color: rgba(0xa6e3a142)`.
- **Motion:** `transition: 0.2s cubic-bezier(0.16, 1, 0.3, 1)`.
- **Rust Mapping:** `native/crates/app/src/workbench/editor_view.rs` (`run-cpp-code`, lines 338–367) — **Updated `run_size` 18.0 → 17.6.**

---

## 3. Editor Canvas & Gutter

### 3.1 Smooth Glowing Caret
- **CSS Selector:** `.monaco-editor .cursors-layer .cursor`
- **Colors:** `linear-gradient(180deg, #cba6f7 0%, #89b4fa 100%)`
- **Geometry:** width `2px`, `border-radius: 2px`.
- **Glow / Elevation:**
  - Primary: `0 0 12px rgba(203, 166, 247, 0.80)` → GPUI `blur_radius: px(6.), color: rgba(0xcba6f7cc)`
  - Secondary: `0 0 4px rgba(137, 180, 250, 0.55)` → GPUI `blur_radius: px(2.), color: rgba(0x89b4fa8c)`
- **Motion:** `left 0.08s cubic-bezier(0.16, 1, 0.3, 1)` (`SMOOTH_CARET_MS = 80.`).
- **Rust Mapping:**
  - `native/crates/app/src/workbench/editor_view.rs` (lines 2812–2842) — **Updated glow sigmas & alphas to exact 1:1.**
  - `native/crates/app/src/workbench/editor_view/cursor_blink.rs` (line 103) — **Updated `SMOOTH_CARET_MS` 85. → 80.**

### 3.2 Active Line Number
- **CSS Selector:** `.monaco-editor .margin-view-overlays .active-line-number`
- **Colors:** Active `#cba6f7`, Inactive `#585b70` (from `settings.json`).
- **Typography & Scale:** `font-weight: 700`, `transform: scale(1.08)`.
- **Rust Mapping:** `native/crates/app/src/workbench/editor_view.rs` (line 2492). Removed unused `active_number` field from `LineColors` to eliminate compiler warning.

### 3.3 Current Line Highlight
- **CSS Selector:** `.monaco-editor .view-overlays .current-line`
- **Colors:** `linear-gradient(90deg, rgba(203, 166, 247, 0.09) 0%, rgba(137, 180, 250, 0.03) 65%, transparent 100%)`
- **Geometry:** `border: none`, `border-radius: 6px`.
- **Rust Mapping:** `native/crates/app/src/workbench/editor_view.rs` — **Updated from flat fill to exact 2-segment flex gradient (matching the 3-stop CSS fade to transparent at 100%) + `rounded(px(6.))`. Removed unused `line_border_width`, `line_background`, `line_border`.**

### 3.4 Matching Brackets Highlight
- **CSS Selector:** `.monaco-editor .bracket-match`
- **Colors:** BG `rgba(203, 166, 247, 0.20)` (`0xcba6f733`), Border `1px solid rgba(203, 166, 247, 0.55)` (`0xcba6f78c`).
- **Geometry:** `border-radius: 4px`.
- **Glow / Elevation:** `0 0 8px rgba(203, 166, 247, 0.25)` → GPUI `blur_radius: px(4.), color: rgba(0xcba6f740)`.
- **Rust Mapping:** `native/crates/app/src/workbench/editor_view.rs` (lines 2663–2686) — **Already exact 1:1.**

### 3.5 Rainbow Brackets & Guides (`settings.json`)
- Brackets 1–6: `#f9e2af`, `#cba6f7`, `#89dceb`, `#fab387`, `#a6e3a1`, `#f5c2e7`; unexpected: `#f38ba8`.
- Active guides 1–6: `#cba6f766`, `#89b4fa66`, `#94e2d566`, `#fab38766`, `#a6e3a166`, `#f5c2e766`.

---

## 4. Floating Overlays & Widgets

### 4.1 Command Palette (`Ctrl+Shift+P`)
- **CSS Selector:** `.quick-input-widget` & `#command-blur` (`vscode-script.js`)
- **Colors:**
  - Card BG: `linear-gradient(180deg, #2e303e 0%, #1e1f29 100%)`
  - Border: `1px solid rgba(203, 166, 247, 0.22)` (`0xcba6f738`)
  - Backdrop `#command-blur`: `rgba(10, 11, 16, 0.48)` (`0x0a0b107a`)
  - Selected row: `linear-gradient(90deg, rgba(203, 166, 247, 0.22) 0%, rgba(137, 180, 250, 0.10) 100%)`
- **Geometry:** Centered, `max-width: min(640px, 92vw)`, `border-radius: 18px`, padding `14px`.
- **Glow / Elevation:**
  - Shadow: `0 24px 64px rgba(0, 0, 0, 0.72)` → GPUI `offset(0, 24), blur_radius: px(32.), color: rgba(0x000000b8)`
  - Halo: `0 0 28px rgba(203, 166, 247, 0.10)` → GPUI `offset(0, 0), blur_radius: px(14.), color: rgba(0xcba6f71a)`
- **Motion:** Open `160ms` cubic ease-out, Close `130ms` cubic ease-out. Respects `self.is_motion_reduced()`.
- **Rust Mapping:** `native/crates/app/src/workbench/quick_input_view.rs` (`RADIUS`, card bg/shadow, backdrop) — **Updated to exact 1:1.**

### 4.2 IntelliSense Suggest Widget
- **CSS Selector:** `.monaco-editor .suggest-widget`
- **Colors:** BG `linear-gradient(180deg, #2b2d3c 0%, #1d1e28 100%)`, Border `1px solid rgba(203, 166, 247, 0.25)` (`0xcba6f740`).
- **Geometry:** `border-radius: 12px`, padding `4px`.
- **Glow / Elevation:**
  - Shadow: `0 16px 40px rgba(0, 0, 0, 0.60)` → GPUI `offset(0, 16), blur_radius: px(20.), color: rgba(0x00000099)`
  - Rim glow: `0 0 12px rgba(203, 166, 247, 0.14)` → GPUI `offset(0, 0), blur_radius: px(6.), color: rgba(0xcba6f724)`
- **Motion:** `popupSmoothIn 140ms cubic-bezier(0.16, 1, 0.3, 1)` (slide `±6px` + fade).
- **Rust Mapping:** `native/crates/app/src/workbench/suggest_widget.rs` (lines 442–466) — **Updated border & shadow offset to exact 1:1.**

### 4.3 Hover Tooltip
- **CSS Selector:** `.monaco-hover, .monaco-editor-hover`
- **Colors:** BG `linear-gradient(180deg, #303242 0%, #1e1f29 100%)`, Border `1px solid rgba(203, 166, 247, 0.24)`.
- **Geometry:** `border-radius: 14px`.
- **Glow / Elevation:** `0 14px 36px rgba(0, 0, 0, 0.58)` → GPUI `offset(0, 14), blur_radius: px(18.), color: rgba(0x00000094)`.
- **Motion:** `popupSmoothIn 160ms cubic-bezier(0.16, 1, 0.3, 1)`.
- **Rust Mapping:** `native/crates/app/src/workbench/content_hover_view.rs` (lines 158–175) — **Updated shadow offset & blur to exact 1:1.**

### 4.4 Find Widget (`Ctrl+F`)
- **CSS Selector:** `.monaco-editor .find-widget`
- **Colors:** BG `linear-gradient(180deg, #2e303e 0%, #1e1f29 100%)`, Border `1px solid rgba(203, 166, 247, 0.25)` (`0xcba6f740`).
- **Geometry:** `border-radius: 12px`, `min-height: 36px`.
- **Glow / Elevation:** `0 12px 32px rgba(0, 0, 0, 0.55)` → GPUI `offset(0, 12), blur_radius: px(16.), color: rgba(0x0000008c)`.
- **Rust Mapping:** `native/crates/app/src/workbench/find_widget.rs` — **Updated shadow offset & blur to exact 1:1; removed unused `const SHADOW_BLUR` warning.**

---

## 5. Activity Bar Top & Side Bar (Explorer)

### 5.1 Compact Activity Bar Icons
- **CSS Selector:** `.part.sidebar > .title > ... > .action-item.icon`
- **Colors:**
  - Active Icon: `#cba6f7`, Active BG: `linear-gradient(135deg, rgba(203, 166, 247, 0.22) 0%, rgba(137, 180, 250, 0.10) 100%)` (`0xcba6f738` → `0x89b4fa1a`), Border: `1px solid rgba(203, 166, 247, 0.36)` (`0xcba6f75c`)
  - Inactive Icon: `#7f849c`, Hover Icon: `#cdd6f4`, Hover BG: `rgba(203, 166, 247, 0.09)` (`0xcba6f717`), Hover Border: `rgba(203, 166, 247, 0.18)` (`0xcba6f72e`)
- **Geometry:** strip height `36px`, icon pill height `26px`, `border-radius: 8px`.
- **Glow / Elevation:** Active `0 0 12px rgba(203, 166, 247, 0.16)` → GPUI `blur_radius: px(6.), color: rgba(0xcba6f729)`.
- **Rust Mapping:** `native/crates/app/src/workbench/side_bar.rs` (lines 114–143) — **Updated to exact 1:1.**

### 5.2 Explorer Tree Rows
- **CSS Selector:** `.explorer-folders-view .monaco-list .monaco-list-row`
- **Colors:**
  - Hover (unselected): BG `rgba(203, 166, 247, 0.09)` (`0xcba6f717`), Border `rgba(203, 166, 247, 0.24)` (`0xcba6f73d`)
  - Selected: BG `linear-gradient(90deg, rgba(203, 166, 247, 0.22) 0%, rgba(137, 180, 250, 0.08) 100%)` (`0xcba6f738` → `0x89b4fa14`), Border `1px solid rgba(203, 166, 247, 0.44)` (`0xcba6f770`), Left Accent `3px solid #cba6f7`, Text `#ffffff`
- **Geometry:** `border-radius: 6px`, horizontal inset `6px`.
- **Twisties:** Hidden (`opacity: 0`) until row hover (`opacity: 0.75`).
- **Rust Mapping:** `native/crates/app/src/workbench.rs` (lines 2340–2396) — **Updated selected gradient & border to exact 1:1.**

---

## 6. Status Bar & Integrated Terminal Panel

### 6.1 Status Bar
- **Config (`settings.json` line 43):** `"workbench.statusBar.visible": false` (hidden by default in the user's active VS Code setup).

### 6.2 Bottom Panel & Integrated Terminal
- **CSS Selectors:** `.monaco-workbench .part.panel.bottom`, `.part.panel > .title`, `.composite-bar .action-item`, `.pane-body.integrated-terminal`
- **Colors:**
  - Panel top border: `1px solid rgba(203, 166, 247, 0.16)` (`0xcba6f729`); `settings.json` `"panel.border": "#cba6f71f"`
  - Active panel tab pill: FG `#cba6f7`, weight `600`, BG `linear-gradient(135deg, rgba(203, 166, 247, 0.20) 0%, rgba(137, 180, 250, 0.09) 100%)`, Border `rgba(203, 166, 247, 0.36)`
  - Inactive panel tab hover: FG `#cdd6f4`, BG `rgba(203, 166, 247, 0.08)`, Border `rgba(203, 166, 247, 0.16)`
  - Panel title action hover: FG `#cba6f7`, BG `rgba(203, 166, 247, 0.12)`, `border-radius: 6px`, transition `0.16s ease`
  - Terminal active tab entry: BG `rgba(203, 166, 247, 0.14)`, `border-radius: 6px`, indicator `#cba6f7`
  - Terminal foreground / selection: `#cdd6f4` / `#cba6f730` (`settings.json` lines 341–343)
- **Geometry:** Panel title height `36px`, no bottom border, `.terminal-wrapper` padding `6px 12px`.
- **Glow / Elevation:**
  - Bottom panel: `0 -10px 30px rgba(0, 0, 0, 0.38)` → GPUI `offset(0, -10), blur_radius: px(15.), color: rgba(0x00000061)`
  - Active panel tab pill: `0 0 8px rgba(203, 166, 247, 0.16)` → GPUI `offset(0, 0), blur_radius: px(4.), color: rgba(0xcba6f729)`
- **Status:** Documented for parity; Rust panel/terminal styling updates not yet applied in this pass.

---

## 7. Compiler Warning Cleanup & CI Verification Status
- Fixed `app` warning: `editor_view.rs` unused field `active_number` (and unused `line_border_width`, `line_background`, `line_border` after gradient migration).
- Fixed `app` warning: `find_widget.rs` unused `const SHADOW_BLUR`.
- Verified `cpp_intellisense.rs` contains zero `.unwrap()`, `.expect()`, `panic!`, `todo!`, or `unimplemented!`.
- Verified `.github/workflows/build-custom-windows.yml` uses `mode: exe-only`, `LTO=off`, `codegen-units=16`, `Swatinem/rust-cache`, pinned SHAs for `dtolnay/rust-toolchain` and `actions/cache`, and `pwsh` for `cargo build --release -p app --locked` so Git Bash `link` does not shadow MSVC `link.exe`.
- **Safety Constraint Respected:** No local `cargo` commands, no `git push`, and no CI triggers were executed. Ready for coordinator commit, push, and `exe-only` GitHub Actions verification.

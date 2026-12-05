# Findings & Architecture Decisions

## Environment
- OS: Windows 10 Pro (x86_64)
- Rust: `rustc 1.96.0-nightly (2026-04-04)` / `cargo 1.96.0-nightly`, target `x86_64-pc-windows-msvc`
- Git: Not a git repository (so `/autofix` CodeRabbit PR workflow does not apply; local quality checks + `cargo clippy` + unit tests will be used instead).

## Aesthetic & Anti-Slop Design Decisions
To avoid generic "AI slop" (neon purple gradients, excessive glow, cheesy bat emojis, fake clutter):
1. **Color Palette — Nevermore Monochrome & Parchment**:
   - Desk surface: Deep matte charcoal/ebony wood grain (`#121214` to `#19181A`), subtle radial vignette, brass/pewter hardware accents (`#9B8A6B`, `#6E6A64`).
   - Paper sheet: Warm aged cotton rag (`#F1ECE1`) with subtle ruled/margin guide, crisp ink (`#1A1817`), optional classic typewriter red ink (`#8C2424`) via the physical ribbon color lever!
   - Typewriter chassis: Cast-iron satin obsidian (`#18181B` / `#222226`) with bevels, machined nickel trim (`#B4B0A8`), glass-ringed round vintage keys (`#161618` dish with `#C8C2B6` nickel bezel and cream `#E8E1D5` legend).
   - No emojis, no neon gradients, no floating SaaS badges. Typography and mechanical craft carry the Wednesday mood.

2. **Technical Stack (Pure Rust)**:
   - `eframe` (0.31 or latest compatible) + `egui`: Immediate-mode GPU-accelerated desktop GUI with `Painter` vector primitives (layered shadows, bezier typebars, rotating ribbon spools, beveled keycaps, crisp fonts).
   - `rodio`: Pure-Rust audio playback using custom `Source` / `SamplesBuffer` procedural DSP synthesis (no external `.wav` files required, deterministic & instantaneous zero-latency trigger).
   - `serde` + `serde_json`: Note persistence in `%APPDATA%/NevermoreTypewriter/notes.json` (plus export to `.txt` / `.md`).
   - `chrono`: Timestamps for manuscript notes.

3. **Physical Typewriter Mechanics Below Notes**:
   - **Notes / Paper Viewport (Top)**: Centered realistic 80-column manuscript page rising out of the typewriter platen roller! As you type, the current line sits right above the platen/typebar strike zone (or scrolls naturally like paper feeding up through the carriage), and the carriage horizontally shifts subtly with the cursor column so the striking point stays centered over the typebar basket!
   - **Typewriter Machine (Bottom)**:
     - **Platen & Carriage Assembly**: Rubber platen roller with knurled left/right knobs, chrome paper bail with small rubber rollers holding the paper down, red/black bi-color cloth ribbon threaded through the central vibrator fork.
     - **Typebar Basket**: Fan of 26+ radial steel typebars resting in the slotted crescent segment; whenever a key is pressed, the corresponding typebar snaps upward along its arc toward the ribbon vibrator, strikes, and springs back.
     - **Chassis & Controls**: Ribbon color toggle lever (Black / Red / Stencil-Off), Margin Release / Bell indicator, Sound Mute toggle, Manuscript Binder toggle.
     - **QWERTY Mechanical Keybed**: Staggered 4-row round nickel-bezel glass-dish typewriter keys + wide spacebar + twin Shift keys + Return lever + Backspace. Every real keyboard keystroke animates the exact key plunging down with shadow compression, triggers the matching radial typebar, spins the ribbon spools, and fires the synthesized mechanical sound. Clicking keys on screen also types into the note!

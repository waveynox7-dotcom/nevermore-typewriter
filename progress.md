# Progress Log

- [2026-12-04 17:05] Inspected workspace (`c:\Users\Zore\PROJECTS\Type Writer` empty) and verified Rust toolchain (`rustc 1.96.0-nightly`, `x86_64-pc-windows-msvc`).
- [2026-12-04 17:06] Created `task_plan.md`, `findings.md`, `progress.md`, and `Cargo.toml`.
- [2026-12-04 17:08] Implemented `src/model.rs`, `src/storage.rs`, `src/audio.rs`, and `src/ui/*` + `src/app.rs` + `src/main.rs`.
- [2026-12-04 17:11] Built `/generative_ui` interactive preview artifact (`typewriter-preview.html`).
- [2026-12-04 17:12] Fixed 3 initial compile issues and 16 Clippy/lint issues.
- [2026-12-04 17:16] Verified `cargo test` (3/3 passed), `cargo clippy --all-targets -- -D warnings` (clean), and `cargo build --release` (succeeded).
- [2026-12-04 17:23] Updated app & inline preview to match Wednesday's enclosed-hood typewriter with mahogany keywell, zigzag wire paper rack, boxed WA monogram crest, textured stone rag paper, and Courier Bold (`courbd.ttf`) ink bleed. `cargo test` (3/3), `cargo clippy -- -D warnings`, and `cargo build --release` passed.
- [2026-12-04 17:27] Fixed text baseline alignment (`char_advance` measured from font, zero `jitter_y` bobbing), removed paper speckle dots, set paper color `#D2CCC0`, pinned `WA` crest at top of page, centered spacebar/keybed (`12.65` units), and aligned platen flush with paper bottom. `cargo test` (3/3) and `cargo clippy` passed; `cargo build --release` hit `os error 5` because `target\release\nevermore-typewriter.exe` is currently open.
- [2026-12-04 17:29] `cargo build --release` succeeded and launched `target\release\nevermore-typewriter.exe`.
- [2026-12-04 17:32] Added full note management (`+ New`, `Dup`, `Rename`, `Pin/Unpin`, `Sort: Recent / A-Z`, safe inline `Delete? Yes/No`, `Copy Sheet`, `Export .txt / .md`, `Open Folder`). Verified 4/4 tests, Clippy clean, built release binary, and launched `nevermore-typewriter.exe`.
- [2026-12-04 17:36] Fixed full-card `resp.interact(Sense::click())` stealing clicks from `Del`/`Yes`/`No`/`Dup`/`Rename`/`Pin` in `src/ui/sidebar.rs` by scoping selection click strictly to `header_resp.rect` and using stable `note.id` state. Verified 4/4 tests, Clippy clean, rebuilt release, and relaunched `nevermore-typewriter.exe`.
- [2026-12-04 17:49] Added Wednesday `WA` crest icon via shared `src/crest_sdf.rs` for runtime window/taskbar (`src/icon.rs` + `src/main.rs`) and embedded Windows `.exe` icon (`build.rs` + `rc.exe`). Verified 5/5 tests, Clippy clean, built release, and launched `nevermore-typewriter.exe`.
- [2026-12-05 16:55] Aligned right margin rule & auto-wrap (`MAX_LINE_COLUMNS = 59`, `MARGIN_BELL_COLUMN = 54`), added `• Unsaved` topbar indicator, `Save*` (`Ctrl+S`), `Auto-Save: Off/On` toggle, and `Unsaved Manuscript` close warning dialog (`Save & Close` / `Don't Save` / `Cancel`). Verified 6/6 tests, Clippy clean, rebuilt release, and launched `nevermore-typewriter.exe`.

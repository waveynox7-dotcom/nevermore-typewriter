# Task Plan: Nevermore Typewriter (Wednesday-Inspired Rust Desktop App)

## Goal
Build a realistic, tactile, professional native Rust desktop typewriter + notes application inspired by Wednesday Addams' iconic black vintage German typewriter (1930s Adler / Erika aesthetic).

## Phases
- [x] Phase 1: Environment check & planning files setup
- [x] Phase 2: Scaffold Cargo project (`eframe`, `rodio`, `serde`, `serde_json`, `dirs`, `chrono`) and verify build
- [x] Phase 3: Core domain model (`src/model.rs`, `src/storage.rs`) — notes/manuscripts, typewriter carriage/column/margin state, keystroke physics & typebar animation state, unit tests
- [x] Phase 4: Procedural mechanical audio engine (`src/audio.rs`) — pure-Rust PCM synthesis for key clack, spacebar, return bell, carriage return, platen scroll
- [x] Phase 5: Custom vector-rendered realistic typewriter & parchment paper UI (`src/ui/paper.rs`, `src/ui/typewriter.rs`, `src/ui/sidebar.rs`, `src/app.rs`)
- [x] Phase 6: Build, run tests, run `cargo clippy`, fix warnings/bugs, polish UX
- [x] Phase 7: Create compact interactive `/generative_ui` preview artifact

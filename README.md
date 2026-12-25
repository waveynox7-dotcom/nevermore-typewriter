# Nevermore Typewriter & Notes

A Wednesday Addams-inspired vintage mechanical typewriter and manuscript notes desktop application built in pure Rust (`eframe`/`egui` + procedural `rodio` mechanical audio).

## Features
- **Realistic 1930s Typewriter Below Your Notes**: Matte-black enclosed hood, central semicircular typebar basket with 42 animated steel typebars, wire type-guide loop, warm mahogany woodgrain keywell, floating silver-rimmed round keys on visible stems, and wide matte-black spacebar.
- **Stationery & Typography**: Clean stone-parchment sheets with Wednesday's `WA` monogram crest at the top of the page, Courier Bold ribbon-ink impression, synchronized horizontal carriage travel, and aligned right-margin bell + wrap (`54`/`59` columns).
- **Bi-Color Ribbon**: Switch between Black and Red ink mid-sentence (`Ctrl+R` or chassis lever).
- **Procedural Pure-Rust Mechanical Audio**: Zero external audio files — synthesized keystroke clack variations, spacebar thud, backspace ratchet, margin bell, and carriage return zip.
- **Manuscript Binder**: Create, duplicate, rename, pin, sort (`Recent` / `A-Z`), search, safely delete/reset, copy, and export notes (`.txt` / `.md`), plus unsaved-changes close warning (`Ctrl+S`, `Ctrl+W`, or `Auto-Save` toggle).
- **Auto-Updater**: Automatically checks GitHub Releases on launch (or via the toolbar Update icon) and downloads, verifies, and swaps `nevermore-typewriter.exe` in place.

## Build from Source
```powershell
cargo test
cargo build --release
```

## Build Standalone Windows Installer (`NevermoreTypewriter-Setup.exe`)
```powershell
.\scripts\build-setup.ps1
```
Output is written to `dist\NevermoreTypewriter-Setup.exe` (statically linked CRT; runs on Windows 10/11 without installing Rust or VC++ Redistributables).

## Publish a New Release (Triggers Auto-Updater)
Bump `version` in `Cargo.toml` and `setup/Cargo.toml`, commit changes, then run:
```powershell
.\scripts\publish-release.ps1 -Notes "Summary of changes"
```

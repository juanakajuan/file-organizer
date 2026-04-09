# File Organizer / Auto-Sorter (Rust) — TODO

## Phase 0 — Project Setup

- [x] Install Rust and Cargo
- [x] Create new project: `cargo new file_organizer`
- [x] Initialize git repository
- [ ] Add dependencies:
  - [x] clap
  - [x] notify
  - [ ] (optional later) serde

---

## Phase 1 — Basic File Sorting (Core Feature)

- [ ] Define target directory (e.g., Downloads)

- [ ] Read all files in directory

- [ ] Skip directories (only process files)

- [ ] Create category folders:
  - [ ] Images/
  - [ ] Documents/
  - [ ] Videos/
  - [ ] Audio/
  - [ ] Archives/
  - [ ] Other/

- [ ] Implement file type detection:
  - [ ] Match by file extension (.jpg, .png, .pdf, etc.)
  - [ ] Create mapping (extension → category)

- [ ] Move files into correct folders

- [ ] Handle errors (file in use, permissions, etc.)

---

## Phase 2 — CLI Interface

- [ ] Add CLI arguments using clap:
  - [ ] `--path <dir>` (target directory)
  - [ ] `--dry-run` (preview without moving files)
  - [ ] `--verbose` (print actions)

- [ ] Print summary:
  - [ ] Files moved per category
  - [ ] Errors encountered

---

## Phase 3 — Safety & Robustness

- [ ] Prevent overwriting files:
  - [ ] Rename duplicates (file(1).txt, file(2).txt)

- [ ] Skip hidden/system files (optional)
- [ ] Add logging for failures
- [ ] Validate directory exists before running

---

## Phase 4 — Real-Time Watching (Auto-Sort)

- [ ] Use notify crate to watch directory
- [ ] Detect new file creation events
- [ ] Trigger sorting logic on new files
- [ ] Debounce events (avoid duplicate triggers)

---

## Phase 5 — Configuration System

- [ ] Create config file (e.g., config.json)

- [ ] Allow custom categories:
  - [ ] Example:
        {
        "images": ["jpg", "png"],
        "code": ["rs", "js"]
        }

- [ ] Load config at startup

- [ ] Fallback to default config if missing

---

## Phase 6 — Advanced Features

- [ ] File renaming rules:
  - [ ] Normalize filenames (lowercase, remove spaces)

- [ ] Date-based sorting:
  - [ ] Sort into folders like 2026/April/

- [ ] Size-based filtering (large files folder)
- [ ] Undo feature (log moves and revert)

---

## Phase 7 — Performance Improvements

- [ ] Parallel file processing (optional)
- [ ] Benchmark large directories
- [ ] Optimize extension matching (HashMap)

---

## Phase 8 — Packaging & Distribution

- [ ] Add README.md with usage instructions
- [ ] Add example config
- [ ] Build release binary: `cargo build --release`
- [ ] Test on different directories
- [ ] (Optional) Publish via crates.io

---

## Stretch Goals

- [ ] GUI version (using egui or similar)
- [ ] Cross-device sync of config
- [ ] Integration with cloud folders (Dropbox, etc.)
- [ ] AI-based file categorization

---

## Definition of Done

- [ ] Can run command and organize a messy folder automatically
- [ ] Supports dry-run and safe file handling
- [ ] Can run continuously and auto-sort new files
- [ ] Configurable without code changes

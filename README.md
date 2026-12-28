# JDCSEWA STUDIO (prototype v0.1)

A modern dark-theme document organizer written in Rust. Inspired by the workflow of NAPS2, but **not a port or replacement for NAPS2**. This repository contains original prototype code, not copied NAPS2 code.

## Features
- Import PNG/JPEG/BMP/TIFF images
- Preview and reorder pages
- Rotate and remove pages
- Export multipage A4 PDF

## Not implemented yet
- Physical scanner integration (WIA/TWAIN/eSCL)
- OCR, searchable PDF, TIFF export, advanced editing

## Build on Windows
1. Install Rust from https://rustup.rs/
2. Open PowerShell in this folder.
3. Run `cargo run --release` to launch.
4. Find `target/release/jdcsewa-studio.exe` after `cargo build --release`.

## GitHub Actions EXE
Create a new GitHub repository, upload the **contents** of this folder including `.github/workflows/windows-exe.yml`, then open **Actions > Build Windows EXE > Run workflow**. After a successful run, download the `jdcsewa-studio-windows-x64` artifact.

## Status
This is starter source code. Windows compilation and scanner hardware were **not tested** in the authoring environment. Dependencies download from crates.io during the first build. The GitHub workflow will show compilation diagnostics if any API changes need adjustment.

## Attribution
NAPS2: https://github.com/cyanfish/naps2 (GPL-2.0-or-later). This prototype is a separate implementation and does not contain copied NAPS2 source.

## v0.2 experimental WIA and OCR
- **Detect scanners** uses Windows WIA COM via PowerShell; lists WIA scanner devices only.
- **Scan (WIA)** opens the native acquisition dialog, saves a scan to a temporary image, and imports it. Requires a working WIA scanner driver. Device output format compatibility depends on driver; experimental.
- **OCR selected** calls the separately installed `tesseract` executable. Add Tesseract to Windows PATH and install language data (`eng` and optionally `hin`). OCR text is displayed and can be saved as TXT.
- **Not yet supported:** TWAIN, automatic feeder multi-page capture, searchable PDF, and built-in OCR binaries.
- **Security:** The bundled WIA PowerShell script is a local helper. Inspect `src/wia.ps1` before running; do not run untrusted scripts.
- **Validation:** This revision has not been compiled or hardware-tested on Windows. GitHub Actions should be used to verify build and report errors.

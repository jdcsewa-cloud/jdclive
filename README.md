# RustScan Studio (prototype v0.1)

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
4. Find `target/release/rustscan-studio.exe` after `cargo build --release`.

## GitHub Actions EXE
Create a new GitHub repository, upload the **contents** of this folder including `.github/workflows/windows-exe.yml`, then open **Actions > Build Windows EXE > Run workflow**. After a successful run, download the `rustscan-studio-windows-x64` artifact.

## Status
This is starter source code. Windows compilation and scanner hardware were **not tested** in the authoring environment. Dependencies download from crates.io during the first build. The GitHub workflow will show compilation diagnostics if any API changes need adjustment.

## Attribution
NAPS2: https://github.com/cyanfish/naps2 (GPL-2.0-or-later). This prototype is a separate implementation and does not contain copied NAPS2 source.

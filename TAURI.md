# Tauri run/build

## Prerequisites (Windows)
1. Install Rust (rustup): https://rustup.rs/
2. Install Microsoft C++ Build Tools (Desktop development with C++)
3. Ensure WebView2 Runtime is installed (usually preinstalled on Windows 11)

## Install Tauri CLI
```powershell
cargo install tauri-cli --version "^2"
```

## Run in dev mode
```powershell
cd src-tauri
cargo tauri dev
```

## Build desktop app
```powershell
cd src-tauri
cargo tauri build
```

The frontend is loaded from the project root (`../`), so `index.html` is used directly.

Notes:
- Console window is disabled on Windows (`windows_subsystem = "windows"`).
- Save/export in Tauri uses native OS save dialog, so the browser warning about site-visible changes is not shown.

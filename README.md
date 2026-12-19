# IISMGR

IISMGR is a Rust Windows web-hosting service with an IIS-inspired JSON control plane. It provides static HTTP hosting, application-pool configuration, site bindings, process-service integration, health and management endpoints, and Windows service lifecycle commands.

## Status

This is a production-oriented foundation, not binary replacement parity for proprietary IIS components. Microsoft IIS modules, Windows Authentication, IIS Administration API, output caching, and the complete MVC/.NET-hosting surface require separate implementation or integration work.

## Build

Run the MSVC checks from PowerShell (the script loads the Visual Studio developer environment first):

```powershell
.\scripts\check-msvc.ps1
```

For a release build, use a Visual Studio Developer PowerShell:

```powershell
cargo build --release
```

## Run directly

```powershell
cargo run -- serve --config .\config\iismgr.json
```

## Run as a Windows service

```powershell
cargo build --release
.\target\release\iismgr.exe install
.\target\release\iismgr.exe start
```

Use `iismgr.exe stop`, `iismgr.exe uninstall`, and `iismgr.exe config-check` for lifecycle operations.

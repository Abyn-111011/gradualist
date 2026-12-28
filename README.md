# Rihlah v56 — Installable Localhost App

Rihlah is a cozy, local-first app that runs entirely in your browser on localhost. No build step, no dependencies, no backend. All data stays on your machine (IndexedDB).

## What's Inside

| File | Purpose |
|------|---------|
| index.html | The complete app — HTML, CSS, and JavaScript inline (~104 KB) |
| server.ps1 | PowerShell HttpListener localhost server (port 8787) |
| pasang.bat | Installer — creates a Windows Startup shortcut + launches the server |
| media/ | Media assets folder |

## How to Install & Run

### Option 1 — One-click install (Recommended)

Double-click **pasang.bat**. This:

1. Creates a Windows Startup shortcut so the app starts automatically on boot
2. Starts the localhost server in the background (hidden window)
3. Opens your browser to http://localhost:8787/

### Option 2 — Manual

Run in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\server.ps1
```

Then open http://localhost:8787/ in your browser.

## Localhost URL

After starting the server, open: **http://localhost:8787/**

To stop the server, close the PowerShell window or end the powershell.exe process.

## Tech

- Single self-contained HTML file (no framework, no bundler)
- PowerShell .NET HttpListener static server
- IndexedDB for local data persistence
- Port 8787

## Version

v56 — built from Rihlah-v3.zip

---

Repo: https://github.com/Abyn-111011/gradualist

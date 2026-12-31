# Workflow Manager

A local-first desktop workflow and task manager built with Tauri v2 (Rust), React (TypeScript), and embedded SQLite. All data stays on your machine — no account, no cloud, no telemetry.

## Features

- Multiple workflows with colors and ordering.
- Tasks with a topic, description, optional due date/time, a category (General, Urgent, Deep Work, Admin, Personal), and completion status.
- Mark and unmark tasks as complete.
- Sort tasks within a workflow by category, due date/time (soonest first, undated last), completion status, topic (A–Z), or created date.
- Filter tasks within a workflow by all / active / completed, and by category.
- Deleting a workflow cascade-deletes its tasks inside a transaction.
- SQLite storage with WAL journaling and enforced foreign keys.
- Database vacuum maintenance to reclaim space after bulk deletes.

## Download & try (Windows)

<div align="center">

[![Download Windows Portable](https://img.shields.io/badge/Download-Windows_Portable-0078D6?style=for-the-badge&logo=windows11)](https://github.com/Ty-Lin10101/Workflow-manager-app/releases/latest/download/Workflow-Manager_Windows-portable.zip)

</div>

Direct download: [Workflow Manager 0.1.0 for Windows (portable)](https://github.com/Ty-Lin10101/Workflow-manager-app/releases/latest/download/Workflow-Manager_Windows-portable.zip)

1. Unzip the downloaded zip anywhere on your computer.
2. Run `WorkflowManager.exe`.

To browse all releases and previous versions, see <https://github.com/Ty-Lin10101/Workflow-manager-app/releases>.

Requirements: Windows 10/11 64-bit with the Microsoft WebView2 Runtime. WebView2 is preinstalled on Windows 10/11; if it is missing, download it from <https://developer.microsoft.com/microsoft-edge/webview2/>.

### Where your data lives

Everything the app saves is stored in the `data/` folder beside `WorkflowManager.exe`. Move or rename the folder and your data comes with it. Delete the folder and the app is completely uninstalled — nothing is left behind on your system. (If no `data/` folder exists next to the executable — for example in a development build — the app falls back to the OS app-local-data directory instead.)

Roadmap: Linux and macOS downloads are planned; the release pipeline already supports adding them.

## Development

Prerequisites:

- Node.js 20+
- Rust stable toolchain
- Tauri v2 platform prerequisites: <https://tauri.app/start/prerequisites/>

```powershell
npm install
npm run tauri dev
```

`npm run tauri dev` starts the full desktop app (Vite dev server plus the Rust backend). Check commands:

```powershell
npm run typecheck
npm run lint
npm run test
npm run build
# Rust checks - run inside src-tauri/
cargo test
cargo clippy -- -D warnings
```

## Building a portable zip locally

```powershell
npx tauri build --no-bundle
npm run package:portable
```

This produces `Workflow-Manager_<version>_<arch>-portable.zip` under `release/` (gitignored), with the same layout as the release download.

## Project structure

The React frontend in `src/` talks to the Rust backend in `src-tauri/` exclusively through typed Tauri IPC commands. The backend is strictly layered: domain entities and use cases depend on abstract ports, SQLite repositories implement those ports, and a composition root wires the concrete implementations; the frontend mirrors this with an API interface seam and state hooks over it.

## License

MIT — see [LICENSE](LICENSE).

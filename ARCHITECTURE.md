# Architecture — Workflow Manager

Local-first desktop workflow manager: **Tauri v2 (Rust) + React (TypeScript/Vite) + embedded SQLite**. This document is the binding cross-language contract for the application.

## Overview

The React frontend talks to the Rust backend exclusively through typed Tauri IPC commands. The backend follows strict layering — use cases depend only on abstract ports; SQLite repositories implement those ports; the composition root (`src-tauri/src/lib.rs`) wires concrete implementations. The database path is resolved portable-first: if a `data/` directory exists next to the executable, the database lives at `<exe_dir>/data/app.db` (portable mode); otherwise it falls back to the OS user app-local-data directory (`<app_local_data_dir>/workflow-manager/app.db`). It runs with `PRAGMA journal_mode = WAL` and `PRAGMA foreign_keys = ON`, and is migrated via a versioned `schema_migrations` table.

## Architecture Diagrams

Solid edges trace the production call path; dashed edges mark swappable implementations and composition-root wiring.

**Layered view — ports and adapters on both sides of the IPC seam:**

```mermaid
flowchart LR
    subgraph FE["React frontend — src/"]
        direction TB
        UI["Presentational components<br/>WorkflowSidebar · TaskToolbar · TaskList · TaskItem · TaskModal · ConfirmDialog"]
        HOOKS["State hooks<br/>useWorkflows · useTasks"]
        API["WorkflowApi interface<br/>src/api/WorkflowApi.ts"]
        TADP["tauriAdapter<br/>invoke() — production"]
        MADP["mockAdapter<br/>in-memory — tests and browser dev"]
        FEROOT["Composition root<br/>src/api/index.ts — getApi()/setApi()"]
    end

    subgraph IPC["Tauri IPC boundary — typed JSON, camelCase"]
        CMD["11 command handlers<br/>interfaces/commands.rs"]
        DTO["DTOs · Clearable · ErrorDto mapping<br/>interfaces/dto.rs · clearable.rs · error.rs"]
    end

    subgraph BE["Rust backend — src-tauri/src/"]
        UC["Use cases<br/>application/use_cases/ — one per operation"]
        PORTS["Ports — traits<br/>application/ports.rs<br/>WorkflowReader/Writer · TaskReader/Writer · CategoryReader · DatabaseMaintenance"]
        DOMAIN["domain/ — entities · validation"]
        MOCKS["In-memory mocks<br/>application/mocks.rs"]
        BEROOT["Composition root<br/>lib.rs — builds AppState"]
    end

    subgraph INFRA["SQLite infrastructure — src-tauri/src/infra/db/"]
        REPOS["SqliteWorkflowRepo · SqliteTaskRepo<br/>SqliteCategoryRepo · SqliteMaintenance"]
        CONN["connection.rs<br/>WAL + foreign_keys · portable-first path"]
        MIG["migrations.rs<br/>versioned schema_migrations"]
    end

    DB[("app.db")]

    UI --> HOOKS --> API
    API -.->|production| TADP
    API -.->|tests and browser dev| MADP
    TADP -->|invoke| CMD
    CMD -->|spawn_blocking| UC
    CMD --- DTO
    UC -->|via Arc&lt;dyn Port&gt;| PORTS
    UC --- DOMAIN
    MOCKS -.->|implement| PORTS
    REPOS -.->|implement| PORTS
    FEROOT -.->|selects the adapter| TADP
    BEROOT -.->|constructs and wires| UC
    REPOS --> CONN
    CONN -->|opens| DB
    MIG -->|versioned schema at startup| DB
```

**One request end to end — marking a task complete (`set_task_completed`):**

```mermaid
sequenceDiagram
    actor User
    participant TI as TaskItem.tsx (checkbox)
    participant HOOK as useTasks.toggle
    participant TA as tauriAdapter
    participant CMD as set_task_completed (command)
    participant SUC as SetTaskCompletion (use case)
    participant TW as TaskWriter (trait port)
    participant SR as SqliteTaskRepo
    participant DB as app.db (SQLite)

    User->>TI: click checkbox
    TI->>HOOK: onToggle(task.id, !task.isCompleted)
    HOOK->>TA: getApi().setTaskCompleted(id, isCompleted)
    TA->>CMD: invoke("set_task_completed", { id, isCompleted })
    CMD->>CMD: spawn_blocking
    CMD->>SUC: handle(id, is_completed)
    SUC->>TW: set_completed(id, is_completed)
    TW->>SR: UPDATE tasks SET is_completed, updated_at
    SR->>DB: UPDATE ... WHERE id = ?
    SR-->>SUC: Task entity
    SUC-->>CMD: Ok(Task)
    CMD-->>TA: TaskDto (serde camelCase)
    TA-->>HOOK: Task
    HOOK->>TA: refresh — invoke("list_tasks", { workflowId, sort, filter })
    TA-->>HOOK: Task[] re-sorted and re-filtered
    HOOK-->>TI: setState — React re-renders the list
```

## Data Rules

- Timestamps are UTC epoch **milliseconds** (`i64` in Rust, `number` in TS). `due_at`/`dueAt` `null` = no due date.
- JSON keys over IPC are **camelCase**; Rust command arguments are snake_case (Tauri converts automatically); Rust response DTOs use `#[serde(rename_all = "camelCase")]`.
- Update payloads distinguish *absent* (leave unchanged) from *null* (clear) for `color` and `dueAt`. Use-case inputs model this as double-`Option` (`Option<Option<T>>`); because Tauri's command-argument deserialization collapses `null` and missing keys into the same `visit_none` path, the IPC command parameters decode those fields through `interfaces::clearable::Clearable<T>` (absent / clear / set), which is then converted into the double-`Option`.

## SQLite Schema (migration v1)

```sql
CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL);
CREATE TABLE workflows (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  color TEXT,
  position INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE TABLE categories (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL UNIQUE);
CREATE TABLE tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  workflow_id INTEGER NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
  topic TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  due_at INTEGER,
  category_id INTEGER NOT NULL REFERENCES categories(id),
  is_completed INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE INDEX idx_tasks_workflow ON tasks(workflow_id);
-- seed categories in id order: General, Urgent, Deep Work, Admin, Personal
```

## IPC Commands (Tauri v2)

| Command | Payload (JS, camelCase) | Returns |
|---|---|---|
| `list_workflows` | — | `Workflow[]` |
| `create_workflow` | `{ name, color?, position? }` | `Workflow` |
| `update_workflow` | `{ id, name?, color?, position? }` | `Workflow` |
| `delete_workflow` | `{ id }` | `null` |
| `list_tasks` | `{ workflowId, sort: { field, direction }, filter: { status, categoryId? } }` | `Task[]` |
| `create_task` | `{ workflowId, topic, description?, dueAt?, categoryId }` | `Task` |
| `update_task` | `{ id, topic?, description?, dueAt?, categoryId? }` | `Task` |
| `set_task_completed` | `{ id, isCompleted }` | `Task` |
| `delete_task` | `{ id }` | `null` |
| `list_categories` | — | `Category[]` |
| `vacuum_database` | — | `null` |

`sort.field`: `due_date | category | status | topic | created`; `direction`: `asc | desc`.
`filter.status`: `all | active | completed`. Sort semantics (shared by the SQLite `ORDER BY`, the domain comparator, and the TS mock): due-date soonest-first with **nulls last in both directions**; category by category name A–Z; status incomplete-first (asc); topic A–Z case-insensitive; created by epoch oldest-first; ties broken by `id ASC` (stable).

## DTO & Error Shapes

- Rust response DTOs: `WorkflowDto`, `TaskDto`, `CategoryDto` (`src-tauri/src/interfaces/dto.rs`) serialize with camelCase keys; shapes mirror the TS `Workflow`/`Task`/`Category` types below.
- Errors serialize as `{ "code": "VALIDATION" | "NOT_FOUND" | "DB" | "CONFLICT" | "INTERNAL", "message": "human readable" }` — `AppError` lives in `application/error.rs`, mapped by `interfaces::error::to_error_dto`.
- TS types (`src/types/index.ts`):

```ts
Workflow { id: number; name: string; color: string | null; position: number; createdAt: number; updatedAt: number }
Task { id: number; workflowId: number; topic: string; description: string; dueAt: number | null; categoryId: number; isCompleted: boolean; createdAt: number; updatedAt: number }
Category { id: number; name: string }
TaskSort { field: 'due_date'|'category'|'status'|'topic'|'created'; direction: 'asc'|'desc' }
TaskFilter { status: 'all'|'active'|'completed'; categoryId?: number | null }
ApiError { code: 'VALIDATION'|'NOT_FOUND'|'DB'|'CONFLICT'|'INTERNAL'; message: string }
CreateWorkflowInput { name: string; color?: string | null; position?: number }
UpdateWorkflowInput { name?: string; color?: string | null; position?: number }
CreateTaskInput { topic: string; description?: string; dueAt?: number | null; categoryId: number }
UpdateTaskInput { topic?: string; description?: string; dueAt?: number | null; categoryId?: number }
```

## TS State Contract (hook signatures)

```ts
useWorkflows(): {
  workflows: Workflow[]; selectedId: number | null; loading: boolean; error: ApiError | null;
  select(id: number | null): void;
  create(input: CreateWorkflowInput): Promise<void>;
  update(id: number, input: UpdateWorkflowInput): Promise<void>;
  remove(id: number): Promise<void>;
}
useTasks(selectedWorkflowId: number | null): {
  tasks: Task[]; categories: Category[]; sort: TaskSort; filter: TaskFilter;
  loading: boolean; error: ApiError | null;
  setSort(sort: TaskSort): void; setFilter(filter: TaskFilter): void;
  create(input: CreateTaskInput): Promise<void>;
  update(id: number, input: UpdateTaskInput): Promise<void>;
  toggle(id: number, isCompleted: boolean): Promise<void>;
  remove(id: number): Promise<void>;
}
```

## Module Map

- **Rust `domain/`** — `entities.rs` (Workflow, Task, Category), `validation.rs` (input validation).
- **Rust `application/`** — `error.rs` (AppError, ErrorCode, ErrorDto), `ports.rs` (WorkflowReader/WorkflowWriter/TaskReader/TaskWriter/CategoryReader/DatabaseMaintenance + input structs), `sorting.rs` (TaskSortSpec/TaskFilterSpec + field/direction/status enums), `use_cases/` (CreateWorkflow, UpdateWorkflow, DeleteWorkflow, ListWorkflows, CreateTask, UpdateTask, SetTaskCompletion, DeleteTask, ListTasks, ListCategories — each takes `Arc<dyn Port(s)>`), `mocks.rs` (in-memory port impls for tests).
- **Rust `infra/db/`** — `connection.rs` (open + pragmas + path resolution: `portable_data_dir` detects a `data/` folder beside the executable, `resolve_database_path` returns `<exe_dir>/data/app.db` in portable mode, else falls back to `database_path`'s `<app_local_data_dir>/workflow-manager/app.db`), `migrations.rs` (versioned runner), `vacuum.rs`, `repos/` (SqliteWorkflowRepo, SqliteTaskRepo, SqliteCategoryRepo, SqliteMaintenance).
- **Rust `interfaces/`** — `dto.rs` (serde DTOs + entity→DTO conversions), `error.rs` (AppError→ErrorDto mapping), `clearable.rs` (`Clearable<T>`: absent/clear/set decoding for nullable update fields over IPC), `commands.rs` (11 `#[tauri::command]` handlers), `state.rs` (AppState: injected `Arc<dyn DatabaseMaintenance>` + use cases only; no concrete repos).
- **TS `src/api/`** — `WorkflowApi.ts` (interface, one method per IPC command), `tauriAdapter.ts` (Tauri `invoke` impl), `mockAdapter.ts` (in-memory impl), `index.ts` (composition root: `getApi()`/`setApi()`/`createMockApi()`).
- **TS `src/state/`** — `useWorkflows`, `useTasks` hooks.
- **TS `src/components/`** — `WorkflowSidebar`, `TaskToolbar`, `TaskList`, `TaskItem`, `TaskModal`, `ConfirmDialog` (presentational).

## SOLID Mapping

- **S** — connection/migrations, repositories, entities/validation, use cases, IPC handlers, state hooks, and presentational components are strictly separated modules (see Module Map).
- **O** — sorting/filtering is driven by the `TaskSortField`/`SortDirection`/`TaskStatusFilter` enums and specs; new criteria extend the enum + strategy without touching core logic. The migration runner accepts new versions without editing old migrations.
- **L** — every port has swappable implementations: `mocks.rs` + `mockAdapter.ts` for tests, SQLite repos in production.
- **I** — six focused traits (`WorkflowReader`, `WorkflowWriter`, `TaskReader`, `TaskWriter`, `CategoryReader`, `DatabaseMaintenance`); no god-interface. TS mirrors this with the `WorkflowApi` seam per command.
- **D** — use cases depend on `Arc<dyn Port>`; hooks depend on the `WorkflowApi` interface only. Concrete implementations are injected at the composition roots: `src-tauri/src/lib.rs` and `src/api/index.ts`.

## Local Development

```powershell
npm install                                  # frontend deps (generates package-lock.json)
npm run dev                                  # vite dev server only (browser, no backend)
npx @tauri-apps/cli dev                      # full desktop app (or: cargo install tauri-cli; cargo tauri dev)
npm run typecheck; npm run lint; npm run test; npm run build
cd src-tauri; cargo check; cargo test; cargo clippy -- -D warnings
```

`dist/` must exist for Rust compilation to succeed (`frontendDist: ../dist` is embedded by `tauri::generate_context!`); a committed `dist/.gitkeep` guarantees this in fresh checkouts. Vite runs with `build.emptyOutDir: false` so builds never delete the `.gitkeep`; stale hashed assets may accumulate locally (safe to remove everything except `.gitkeep`). `src-tauri/icons/icon.ico` is a minimal placeholder committed because tauri-build requires it to generate the Windows resource file; real bundling/icons remain out of scope.

## CI

`.github/workflows/ci.yml` runs on push/PR to `main`:
- **backend** (ubuntu-latest): installs the webkit2gtk/gtk system dependencies, then `cargo test` and `cargo clippy -- -D warnings` in `src-tauri/`.
- **frontend** (ubuntu-latest): `npm ci`, then `npm run lint`, `npm run typecheck`, `npm run test`, `npm run build`.
- `.github/workflows/release.yml` additionally runs the portable packaging and GitHub Release flow on pushed `v*` tags and manual `workflow_dispatch` (see Portable Distribution).

## Portable Distribution

- **Zip layout (once extracted):** a folder containing `WorkflowManager.exe`, `data/` (ships a README.txt placeholder; the app creates `app.db` inside on first run), and `QUICKSTART.txt`.
- **Local packaging:** `scripts/package-portable.mjs`, run via `npm run package:portable` after `npx tauri build --no-bundle`, produces `Workflow-Manager_<version>_<arch>-portable.zip` (e.g. `Workflow-Manager_0.1.0_x64-portable.zip`) under `release/` (gitignored).
- **Release pipeline:** `.github/workflows/release.yml` triggers on pushing a `v*` tag (and on manual `workflow_dispatch`); it builds on `windows-latest` via a matrix `include` list structured so Linux/macOS entries can be appended later, always uploads the zip as a workflow artifact, and attaches it to a GitHub Release when triggered by a tag.
- **Data rule:** the packaged executable runs in portable mode — `resolve_database_path` stores the database at `<exe_dir>/data/app.db` because the zip ships a `data/` folder beside the exe; without it, the app-local-data fallback applies (see Overview). Dev builds are unaffected.

## Integration Notes

**Integration fixes:**
1. `src-tauri/src/lib.rs` now resolves the database file through the persistence layer's tested `database_path` helper (`<app_local_data_dir>/workflow-manager/app.db`) instead of a divergent local `workflow-manager.db` constant next to the data-dir root.
2. `interfaces/clearable.rs` (new): `Clearable<T>` decodes update-command fields into absent / clear / set. Plain `Option<Option<T>>` command params could not honor the documented "null = clear, absent = unchanged" wire contract because Tauri (v2.13) maps both a missing key and an explicit `null` onto `visit_none`; `Clearable` distinguishes them via the `deserialize_any` path (missing key → Tauri's "missing required key" error → `Absent`; explicit `null` → `visit_unit` → `Clear`). Used by `update_workflow.color` and `update_task.due_at`; converted to the double-`Option` use-case inputs.
3. `interfaces/state.rs`: `AppState` no longer stores the concrete SQLite repos or the raw connection (an interfaces→infra boundary leak); it holds only the injected `Arc<dyn DatabaseMaintenance>` and use cases. Concrete construction happens solely in the `lib.rs` composition root.

**Check results (all green):** `cargo test` (97 unit tests + `tests/integration.rs` full-stack test: migrations → workflow + task creation → completion toggles → sort incl. due-date nulls-last both directions → filters → due-date clear via update → cascade delete → reopen connection proving persistence → vacuum smoke), `cargo clippy -- -D warnings` (also clean with `--all-targets`), `npm run lint`, `npm run typecheck`, `npm run test` (83 tests), `npm run build` (`tsc --noEmit` + vite).

**Known limitations:**
- Desktop bundling (`tauri build`, installers) and icons were not exercised (out of scope per contract); verification is `cargo test`/`clippy` + `tsc` + `vite build`.
- The `Clearable` absent-detection relies on Tauri's `"missing required key"` argument error message (tauri 2.13.1); a future Tauri rewording would surface missing update fields as explicit `InvalidArgs` command errors rather than silently corrupting data, but the coupling should be re-verified on Tauri upgrades.
- End-to-end IPC (webview → command) was not exercised headlessly; the `Clearable` decoding is covered by unit tests that mirror Tauri's `CommandItem` deserializer semantics, and the full SQLite stack is covered by `src-tauri/tests/integration.rs`.
- The TS mock adapter sorts categories case-insensitively while the SQLite repo uses binary collation; equivalent for the seeded category names, divergent only for hypothetical mixed-case custom categories (categories are fixed seed data).

# Architecture and design choices

This document explains the concepts implemented in TestingIA, how and where
each one is implemented, and which choices were made during development and
why. Read the [README](README.md) first for what the application does.

## What to build and run

```bash
./scripts/dev.sh
# then open http://localhost:4200 (development) or http://localhost:8080
```

`scripts/dev.sh` builds everything and starts the application. It echoes
every command it runs, so reading its output doubles as a tour of the
toolchain — and it is the one entry point for building this repository.

- `scripts/build.sh` — prerequisites, module-boundary checks, `npm ci`,
  `ng build shell` (which type-checks the two module libraries), `cargo build`.
- `scripts/dev.sh` — the above, then the Rust API server (port 8080) and the
  Angular dev server with live reload (port 4200, `/api` proxied to the Rust
  server through `frontend/proxy.conf.json` — same URLs as production, no
  CORS).
- Optional environment variables: `TESTINGIA_PORT` (default `8080`),
  `TESTINGIA_FRONTEND_FOLDER` (default `frontend/dist/shell/browser`). A
  missing frontend build stops the application at startup with a clear
  message instead of serving a broken UI.

To run the automated tests: `cargo test --workspace`.

## Repository layout

```
crates/
├── greeting/                 the Greeting module (its own crate)
│   └── src/
│       ├── domain.rs         domain layer: entity + rules
│       ├── application.rs    application layer: use cases + persistence port
│       ├── persistence.rs    persistence layer: stores greetings
│       └── api.rs            interface layer: the module's HTTP API
├── world/                    the World module (same four layers, mirrored)
└── app/                      the composition root (the single binary)
    └── src/main.rs
frontend/                     Angular workspace
├── projects/greeting/        the Greeting module's UI library
│   └── src/public-api.ts     the library's port: its only importable surface
├── projects/world/           the World module's UI library
├── projects/shell/           the composition root of the UI (the app)
└── proxy.conf.json           dev proxy: /api -> localhost:8080
scripts/build.sh, scripts/dev.sh
```

## Concepts implemented, and where

### 1. Modular monolith

One deployable unit (the single `testingia` binary) containing two
independent business modules, Greeting and World. The modularity is enforced
by the build system, not only by convention:

- Each module is its own library crate: [`crates/greeting`](crates/greeting)
  and [`crates/world`](crates/world).
- Neither crate lists the other as a dependency, so the Rust compiler makes it
  impossible for one module to use the other.
- Only the binary crate, [`crates/app`](crates/app), depends on both: it is
  the composition root.

The composition root (`crates/app/src/main.rs`) is the only code aware of
both modules: it builds each module's router with the chosen service
implementation, merges and mounts both under `/api`, and serves the frontend
as static files. Each module is understandable on its own: reading its four
files in order (domain, application, persistence, api) tells the whole story,
and the module could be extracted into its own service by copying its crate
and adding a transport between the composition root and it.

### 2. Clean Architecture inside each module

The dependencies point inward only:

| Layer        | Greeting                             | World                             | Depends on                 |
| ------------ | ------------------------------------ | --------------------------------- | -------------------------- |
| Domain       | `crates/greeting/src/domain.rs`      | `crates/world/src/domain.rs`      | nothing                    |
| Application  | `crates/greeting/src/application.rs` | `crates/world/src/application.rs` | domain                     |
| Persistence  | `crates/greeting/src/persistence.rs` | `crates/world/src/persistence.rs` | application (for the port) |
| Interface    | `crates/greeting/src/api.rs`         | `crates/world/src/api.rs`         | application                |

- **Domain** holds the entity (`Greeting` / `World`) and the rule it must
  obey: it has text/a name, and surrounding whitespace is not part of it
  (`Greeting::new` / `World::new`). The domain knows nothing about HTTP, JSON
  or storage — not even serde.
- **Application** declares the service interface `GreetingService` /
  `WorldService` (the use cases) and the repository port
  `GreetingRepository` / `WorldRepository` — what the use cases need from
  persistence, expressed as an interface *owned by the application layer*.
  This is the dependency-inversion move: the persistence layer implements a
  contract the application defined, so dependencies still point inward.
- **Persistence** implements that port. Today only the working mock exists:
  `InMemoryGreetingRepository` / `InMemoryWorldRepository`, holding data
  behind a `RwLock`, seeded with three entries. The use cases assign ids by
  asking the repository (`next_id`) and hand over entities for storage
  (`save`) — they never touch data structures directly.
- **Interface** is the only layer touching HTTP. Request/response DTOs
  (`AddGreetingRequest`, `GreetingResponse`, ...) live here and are mapped to
  and from domain objects, so the domain never carries serialization
  concerns, and use-case errors are translated to HTTP status codes (422 for
  an invalid entry).

### 3. Mocked persistence behind a service interface

Each application layer exposes its service interface with two
implementations, as the current state requires:

- `InMemoryGreetingService` / `InMemoryWorldService`: the working mock,
  delegating storage to the in-memory repository. It supports every use case
  (list, add), seeds a few entries, and additions remain available while the
  application runs.
- `RealGreetingService` / `RealWorldService`: the real implementation stub.
  Every method ends in `unimplemented!(...)` with a message saying the
  feature does not exist yet and pointing to the mock.

Which implementation runs is decided in exactly one place per module, the
`pick_greeting_service` / `pick_world_service` functions of the composition
root (`crates/app/src/main.rs`). Switching to real persistence later means
implementing a real repository in the persistence layer and replacing one
line there; nothing else in the codebase changes.
`InMemory*Service::with_repository` already shows how a real repository gets
injected.

### 4. Frontend: one library per module, composed by a shell

The frontend is an Angular workspace organized as the exact image of the
backend:

- **One library project per module** — `projects/greeting/`,
  `projects/world/` — each owning its panel component and its API service.
  The library's `public-api.ts` is the module's port in the frontend: the
  only surface the shell may import, the counterpart of the service interface
  on the server. The `paths` mapping in `frontend/tsconfig.json` makes
  `greeting` and `world` importable packages.
- **The shell is the frontend's composition root** — `projects/shell/`, the
  counterpart of `crates/app`. It imports both libraries through their public
  APIs, mounts both panels, and composes the displayed message, the one
  behavior that belongs to neither module (see the decision below).
- **Boundaries are checked.** On the backend the compiler enforces module
  independence; in the TypeScript workspace a forbidden import would still
  compile, so `scripts/build.sh` performs the equivalent check: a build fails
  if a module library references the other module. Only the shell may know
  both.
- **Styles follow the same rule.** Each library scopes the styles of its own
  panel (Angular view encapsulation); the shell owns the page layout and the
  message. The two panels' small form styles overlap on purpose: sharing a
  style sheet would be a hidden dependency between modules.
- Panels handle their own loading and error states and show failures inline;
  the shell shows `Loading…` until both modules have reported a choice.

### 5. Reusing a module's UI in another application (`other-app/`)

The library-per-module layout makes the Greeting UI a package, so another
application can embed it instead of rebuilding forms and buttons.
[`other-app/`](other-app) is the demonstration: a deliberately minimal server
(one file, no framework, no architecture) that serves a single page with its
own title and embeds the Greeting UI. Three pieces make it work:

- `frontend/projects/greeting-widget` compiles the `GreetingList` component —
  the very same one the shell uses, untouched — into a framework-agnostic
  **custom element** (`<greeting-panel>`) via Angular Elements
  (`scripts/build.sh` step 5). Any HTML page can embed it.
- `other-app/server.mjs` serves its page and the widget's files, and forwards
  every `/api` request to the TestingIA server, so the reused panel keeps the
  same relative URLs as inside TestingIA.
- The consequence is intended: **the other application does not work unless
  the TestingIA server is running** — it owns no greetings data, it only
  reuses the UI and the module's API.

What the other application had to write: one HTML page and ~100 lines of
server. What it did not have to write: the greetings form, buttons, list
rendering, selection handling, loading and error states — all of that came
with the reused component. The shell's message composition is deliberately
not part of the widget: a host that wants it composes it itself from the
panel's `greetingChosen` event.

## Decisions made, and why

- **Where the message is composed — in the frontend shell.** The
  concatenation of greeting and world is the application's one cross-module
  behavior; it lives in the shell's `App` component (`computed` signal),
  next to the composition of the two panels. Alternative considered: a third
  "message" use case on the server. It was rejected because the message has
  no state and no rule of its own — a server round-trip for one `format!`
  would add ceremony, not clarity. Trade-off to be aware of: another client
  (a CLI, a test) must re-implement the concatenation, and the message
  cannot be exercised server-side.
- **Where the frontend files live — an Angular workspace with one library
  per module (plus a shell).** The README offers three options: a completely
  separate folder with no link to the modules, a separate folder mirrored
  after the modules, or the UI inside each module. A fourth, stronger
  version of "mirrored" was chosen: not just mirrored *folders* in one
  project, but mirrored *build units* — one Angular library per module with
  an explicit public API, plus a shell project. Reasons: it gives the
  frontend the same kind of boundary as the backend (a declared public API
  instead of folder discipline), it makes the composition root of the UI an
  explicit, named thing (the shell, like `crates/app`), and each module's UI
  is extractable with its module. The cost is toolchain ceremony, absorbed
  by `scripts/build.sh` so nobody has to remember the build order. Moving
  each library's files inside its backend crate later (full vertical slices)
  would be a mostly mechanical relocation.
- **Cargo workspace with one crate per module** rather than one crate with
  module folders: it turns "modules must not depend on each other" from a
  convention into a compiler-checked rule. This is the requirement the
  project is about, so the extra `Cargo.toml` files are worth it.
- **Repository pattern between application and persistence.** The README
  requires a service interface with two implementations; adding the
  repository port/adapter split between application and persistence
  demonstrates dependency inversion concretely (persistence implements a
  contract the application owns) and is where real persistence will plug in.
- **axum for HTTP**: module APIs return an axum `Router` built around the
  service interface, and the composition root merges and mounts them — the
  "shared server, independent modules" combination almost for free.
  `tower-http`'s `ServeDir` serves the frontend.
- **Synchronous service and repository interfaces with `RwLock`** rather
  than async traits: trait objects stay simple, in-memory access is fast,
  and the code remains beginner-friendly. The HTTP layer stays async; only
  the (currently in-memory) lower layers are synchronous.
- **Explicit business rule (no empty text/name) in the domain**, so the full
  error path is visible end to end: domain invariant → use-case error type →
  HTTP 422 → error message in the UI.
- **Modern Angular idioms throughout**: standalone components, signals and
  `computed`, the `output()` and `model()` APIs, `inject()` instead of
  constructor injection, built-in control flow (`@for` with `track`), and
  `provideHttpClient` without a router (the application has one view; a
  router would be ceremony).
- **`ng serve` proxy in development**: both servers expose the same `/api`
  paths, so components never know which server they talk to and no CORS
  configuration exists anywhere.
- **Fail-fast startup checks and graceful shutdown** in the composition
  root: a missing frontend build stops the application with a clear message,
  and Ctrl-C shuts the server down cleanly.
- **Tests at every seam** (see below), because a reference implementation
  should prove its own claims.

## Testing

`cargo test --workspace` runs 30 tests, mirrored across the two modules:

- **Domain** (unit tests in `domain.rs`): the entity rule accepts meaningful
  text, trims whitespace, and rejects empty input.
- **Application** (unit tests in `application.rs`): the mock service lists
  seeds, assigns the next id, keeps additions, and rejects empty input.
- **Persistence** (unit tests in `persistence.rs`): the in-memory repository
  seeds, numbers ids, and stores.
- **Interface** (integration tests in `crates/*/tests/api.rs`): the module's
  HTTP API exercised the way the outside world is — GET returns 200 with the
  seeded list, POST returns 201 with the created entry, invalid input gets
  422, and additions show up in subsequent lists.

The frontend is verified by `ng build` (strict type-checking across the
workspace) and by the module-boundary checks in `scripts/build.sh`.

## Where to go next

Adding real persistence: implement the repository methods in the persistence
layer (for example over a database), then flip the one line in the
corresponding `pick_*_service` function of `crates/app/src/main.rs`. No other
file changes.

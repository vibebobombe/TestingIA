# Architecture and design choices

This document explains the concepts implemented in TestingIA, how and where
each one is implemented, and which choices were made during development and
why. Read the [README](README.md) first for what the application does.

## What to build and run

```bash
./scripts/dev.sh
# then open http://localhost:8080
```

`scripts/dev.sh` verifies prerequisites and architectural rules, builds the
single binary, and starts it. There is nothing else to build: the frontend is
plain HTML/CSS/JavaScript, served as static files by the binary itself. It
echoes every command it runs, so reading its output doubles as a tour of the
toolchain.

- `scripts/build.sh` — prerequisites, module-boundary checks, `cargo build`.
- `scripts/dev.sh` — the above, then `cargo run`.
- Optional environment variables: `TESTINGIA_PORT` (default `8080`),
  `TESTINGIA_FRONTEND_FOLDER` (default `frontend`). A missing frontend folder
  stops the application at startup with a clear message instead of serving a
  broken UI.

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
frontend/
├── index.html, app.css, app.js     the shell (composition root of the UI)
├── greeting/greeting.js, greeting.css
└── world/world.js, world.css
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

The dependencies point inward only. The four layers required by the README,
and their files:

| Layer        | Greeting                             | World                             | Depends on                    |
| ------------ | ------------------------------------ | --------------------------------- | ----------------------------- |
| Domain       | `crates/greeting/src/domain.rs`      | `crates/world/src/domain.rs`      | nothing                       |
| Application  | `crates/greeting/src/application.rs` | `crates/world/src/application.rs` | domain                        |
| Persistence  | `crates/greeting/src/persistence.rs` | `crates/world/src/persistence.rs` | application (for the port)    |
| Interface    | `crates/greeting/src/api.rs`         | `crates/world/src/api.rs`         | application                   |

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

### 4. Frontend: mirror layout, shell, enforced boundaries

The frontend is plain HTML/CSS/vanilla-JS (a README constraint), organized so
that it teaches the same module pattern as the backend:

- **One folder per module** — `frontend/greeting/`, `frontend/world/` — each
  owning its panel component (`greeting.js`) and its own stylesheet.
  A module folder talks only to its module's API (`/api/greetings`) and never
  references the other module.
- **The shell is the frontend's composition root** — `index.html` + `app.js`
  + `app.css`, the counterpart of `crates/app`. It mounts both panels and
  composes the displayed message, the one behavior that belongs to neither
  module (see the decision below). Shared UI primitives (page layout, form
  and button styles) live with the shell in `app.css`, so both modules reuse
  them one-way without a hidden third module.
- **Boundaries are checked, not just intended.** `scripts/build.sh` fails the
  build if a module folder references the other module — the frontend
  equivalent of the backend's compiler-enforced independence. (A framework
  with separate build units per module would enforce this even harder, but
  the no-build-step constraint rules that out; the script is the honest
  mechanism available.)
- Modules report their current choice upward through a callback
  (`onGreetingChosen` / `onWorldChosen`); the shell keeps the state and
  renders the message. Panels handle their own loading and error states and
  show failures inline instead of failing silently.

## Decisions made, and why

- **Where the message is composed — in the frontend shell.** The
  concatenation of greeting and world is the application's one cross-module
  behavior; it lives in `frontend/app.js`, next to the composition of the two
  panels. Alternative considered: a third "message" use case on the server
  (in the composition root or a third module). It was rejected because the
  message has no state and no rule of its own — adding a server-side
  round-trip for one `format!` would add ceremony, not clarity. The trade-off
  to be aware of: another client (a CLI, a test) must re-implement the
  concatenation, and the message cannot be exercised server-side.
- **Where the frontend files live — one folder, mirrored inside.** The
  options weighed: a single flat folder (simplest, but the frontend would
  teach nothing); mirrored folders + shell (chosen); per-module UI living
  inside the backend crates (co-locates ownership and helps extraction, but
  muddies two toolchains and its independence is an illusion since the
  JavaScript still ships as one unit); runtime-composed micro-frontends
  (contradicts the single-deployable requirement). The chosen layout keeps
  the pedagogical symmetry with the backend while respecting the
  no-build-step constraint, and migrating to a stricter layout later remains
  a mechanical move.
- **Cargo workspace with one crate per module** rather than one crate with
  module folders: it turns "modules must not depend on each other" from a
  convention into a compiler-checked rule. This is the requirement the
  project is about, so the extra `Cargo.toml` files are worth it.
- **Repository pattern between application and persistence.** The README
  requires a persistence layer *and* a service interface with two
  implementations; the port/adapter split satisfies both and demonstrates
  dependency inversion concretely (persistence implements a contract the
  application owns).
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
- **Vanilla ES modules for the frontend**: `app.js` imports the two module
  files natively — no bundler, per the constraint — and DOM is built with
  `createElement`/`textContent` so no user-provided text is ever parsed as
  HTML.
- **Fail-fast startup checks and graceful shutdown** in the composition
  root: a missing frontend folder or an unusable port stops the application
  with a clear message, and Ctrl-C shuts the server down cleanly — small
  habits worth teaching next to the architecture itself.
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

## Where to go next

Adding real persistence: implement the repository methods in the persistence
layer (for example over a database), then flip the one line in the
corresponding `pick_*_service` function of `crates/app/src/main.rs`. No other
file changes.

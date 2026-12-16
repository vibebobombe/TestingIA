# Architecture and design choices

This document explains the concepts implemented in TestingIA, how and where
each one is implemented, and which choices were made during development and
why. Read the [README](README.md) first for what the application does.

## What to build and run

The project is a Cargo workspace (the server) plus an Angular folder (the
frontend).

```bash
# 1. Build the frontend once (requires Node.js and npm)
cd frontend
npm install
npm run build

# 2. From the repository root, build and run the server (requires Rust)
cargo run

# 3. Open http://localhost:8080
```

The single Rust binary serves both the frontend (static files from
`frontend/dist/frontend/browser`) and the module APIs under `/api`.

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

Inside a module:

| Concern        | Greeting                          | World                          |
| -------------- | --------------------------------- | ------------------------------ |
| Domain model   | `crates/greeting/src/domain.rs`   | `crates/world/src/domain.rs`   |
| Use cases      | `crates/greeting/src/application.rs` | `crates/world/src/application.rs` |
| HTTP API       | `crates/greeting/src/api.rs`      | `crates/world/src/api.rs`      |

Each module is understandable on its own: reading its three files in order
(domain, application, api) tells the whole story, and the module could be
extracted into its own service by copying its crate and adding a transport
between the composition root and it.

### 2. Clean Architecture inside each module

The dependencies point inward only:

- **Domain** (`domain.rs`): the entity (`Greeting` / `World`) plus its id and
  text. It depends on nothing — not even serde; it knows nothing about HTTP,
  JSON or storage.
- **Application** (`application.rs`): the service interface `GreetingService` /
  `WorldService` (the port) with the use cases `list_*` and `add_*`, the
  result and error types of those use cases (`AddGreetingError`,
  `AddWorldError`), and the two implementations of the port. It depends only
  on the domain and on the standard library.
- **API** (`api.rs`): the delivery layer. It translates between JSON messages
  and the use cases: request/response DTOs (`AddGreetingRequest`,
  `GreetingResponse`, …) are defined here and mapped to and from domain
  objects, so the domain never carries serialization concerns. It depends on
  the application layer's interface, never on which implementation is used.

The composition root (`crates/app/src/main.rs`) is the only code aware of both
modules and of the concrete implementations. It builds each module's router
with the chosen service and mounts both under `/api`, then attaches the
frontend as the fallback service. The frontend is also composed there: it
shows the concatenation of the two modules' chosen entries, without the
modules ever meeting.

### 3. Mocked persistence behind a service interface

Each application layer declares one interface with two implementations:

- The working mock, `InMemoryGreetingService` / `InMemoryWorldService`: data
  held behind a `RwLock`, seeded with three entries, supporting every use
  case (list, add; additions stay available while the process runs).
- The real one, `RealGreetingService` / `RealWorldService`: every method ends
  in `unimplemented!(...)` with a message saying the feature does not exist
  yet and pointing to the mock.

Which implementation runs is decided in exactly one place per module, the
`pick_greeting_service` / `pick_world_service` functions of the composition
root (`crates/app/src/main.rs`). Switching to real persistence later means
replacing one line there; nothing else in the codebase changes.

### 4. Mirror structure of the two modules

The two modules are two instances of the same pattern: identical file layout,
identical layer names, identical naming scheme (`list_greetings` /
`list_worlds`, `AddGreetingError::EmptyText` / `AddWorldError::EmptyName`,
`/api/greetings` / `/api/worlds`). Reading one teaches the other; only the
vocabulary differs. The frontend follows the same mirroring: one component
per module (`frontend/src/app/greeting/`, `frontend/src/app/world/`), one
service per module (`greeting.service.ts`, `world.service.ts`), each talking
only to its module's API.

## Choices made, and why

- **Cargo workspace with one crate per module** rather than one crate with
  module folders: it turns "modules must not depend on each other" from a
  convention into a compiler-checked rule, at the cost of a few small
  `Cargo.toml` files. This is the requirement the project is about, so the
  extra files are worth it.
- **axum for HTTP**: the module APIs return an axum `Router` built around the
  service interface, and the composition root merges and mounts them. axum's
  router merging makes the "shared server, independent modules" combination
  almost free. `tower-http`'s `ServeDir` serves the frontend.
- **Synchronous service interface with `RwLock`** rather than async traits:
  trait objects stay simple (no boxing of futures), in-memory access is fast,
  and the code remains beginner-friendly. The HTTP layer stays async; only
  the (currently in-memory) port is synchronous.
- **DTO mapping in the API layer**: explicit request/response types per
  module keep the domain free of serde and make the JSON contract visible at
  a glance.
- **Simple business rule (no empty text/name)** so that the error path — use
  case error type, mapping to HTTP 422 — is exercised and visible without
  complicating anything.
- **Frontend in a separate folder, organized as a mirror of the modules**:
  the README allows it, and it keeps the Rust crates free of any frontend
  concern while still showing the same module pattern in the UI. Angular 20
  standalone components with signals keep the code small. The Angular CLI's
  default generated files (`.vscode`, `tsconfig`, …) are kept as generated.
- **Relative `/api/...` URLs in the frontend**: the same server serves both,
  so no CORS and no configuration are needed.
- **English, commented-lightly code**: the file and layer names carry the
  architecture; comments only appear where a concept needs pointing out (the
  service interface, the switch point, the unimplemented real service).

## Where to go next

Adding real persistence: implement the methods of `RealGreetingService` /
`RealWorldService` (for example over a database), then flip the one line in
the corresponding `pick_*_service` function of `crates/app/src/main.rs`.
No other file changes.

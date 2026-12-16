# TestingIA
This repo is about testing different IA on realizing the same task defined below.

## The task
Build, from scratch, a small web application whose purpose is to demonstrate a
Modular Monolithic Architecture in Rust. It is an educational reference
implementation, not a production system.

## What the application does

The application displays a greeting message composed of two parts: a greeting
and a world, for example "Hello, World!".

Users can:
- See the currently displayed message.
- Browse the greetings available in the application and choose one of them.
- Browse the worlds available in the application and choose one of them.
- See the displayed message update whenever their choice of greeting or world
  changes (e.g. "Good morning, Universe!").
- Add a new greeting and add a new world. Newly added entries immediately
  become available for browsing and selection, and remain available while the
  application runs.

The application comes with a few greetings and a few worlds already available.
The displayed message is simply the concatenation of the chosen greeting and
the chosen world.

## Architecture requirements (non-negotiable)

- The application is a modular monolith: a single Rust server, a single
  deployable unit, containing exactly two independent business modules — a
  Greeting module and a World module.
- Each module owns everything about its concern: its domain models, its
  business logic, its data, and the API through which the outside world
  reaches it. Modules must not depend on each other or reach into each other's
  internals; the only place aware of both is the application's composition
  root. Each module should be understandable and extractable on its own.
- Each module is internally organized following Clean Architecture principles,
  with an explicit separation between layers.
- The two modules share the server and the application's infrastructure
  without this compromising their independence.

## Required current state: mocked persistence

Persistence is not implemented at this stage. Each module's application layer
must expose a service interface with two implementations:
- A working mock implementation that holds the module's data in memory (a few
  pre-seeded entries), fully supporting all the use cases above.
- A real implementation, not developed yet, whose methods clearly
  indicate that the feature is not implemented and the mock should be used.
Which implementation each module uses must be decided in one clearly
identified place in the composition root, so that switching to the real
implementation later is trivial.

## Technology constraints

- Server: Rust. Single binary. Serve both the frontend and the module APIs.
  Choose the libraries you consider appropriate.
- Frontend: Angular. The frontend can be in a totally separated folder with no representation link to the modules, in a totally separated folder but organized in a mirror manner of the modules, or included in each modules to have the UI representation of each module inside the module.

## Deliverable

A complete project that compiles and runs, with the full flow working end to
end using the mock implementations: browse, choose, and add greetings and
worlds. The two modules should read as two instances of the same architectural
pattern: consistent in structure and naming, independent in code.

## Other considerations
This repo is for educational purpose, so the code should be understandable, the code should be as simple as possible avoiding complex technics.
A file at the root, next to README.MD, should present the concepts implemented, how and where it is implemented in the code. This file should also present what choices were made for development and why.
A particular effort should be done to respect the concepts presented in this project, their implementation should be state of the art, while keeping it simple.

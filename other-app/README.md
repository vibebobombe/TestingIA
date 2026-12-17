# other-app

A deliberate non-example: the most basic server possible (no framework, no
architecture, one file) whose only job is to prove that **another application
can reuse the Greeting UI of TestingIA instead of rebuilding it**.

What it does:

- serves one page ([`page.html`](page.html)) with its own title and its own
  page chrome, embedding the `<greeting-panel>` custom element;
- the element is the Greeting UI component of the TestingIA frontend
  (`frontend/projects/greeting`), compiled into a framework-agnostic widget
  by `ng build greeting-widget` (part of `scripts/build.sh`);
- forwards every `/api` request to the TestingIA server, so the reused panel
  keeps its relative URLs — which is why **this application does not work
  unless the TestingIA server is running**.

Run it (after `scripts/build.sh`, with the TestingIA server running):

```bash
node other-app/server.mjs
# then open http://localhost:8090
```

Environment variables: `OTHER_APP_PORT` (default `8090`),
`TESTINGIA_URL` (default `http://127.0.0.1:8080`).

See the root [ARCHITECTURE.md](../ARCHITECTURE.md) for why the Greeting UI
is reusable at all: it is a library with a public API, and this folder is the
demonstration of that choice.

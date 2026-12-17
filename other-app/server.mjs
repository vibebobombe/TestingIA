// The most basic server of the "other application": no framework, no
// architecture, one file. It demonstrates that the Greeting UI of TestingIA
// can be reused as-is by another application:
//
//   1. It serves one static page (page.html) that embeds the
//      <greeting-panel> custom element — the Greeting UI component of the
//      TestingIA frontend, compiled into a framework-agnostic widget by
//      `ng build greeting-widget`.
//   2. It serves that widget's JavaScript and CSS files straight from the
//      TestingIA frontend build output.
//   3. It forwards every /api request to the TestingIA server, so the
//      reused panel keeps using the same relative URLs as in TestingIA.
//
// Consequence: this server is useless on its own. Without the TestingIA
// server running, the page loads but the panel cannot load or add greetings.

import { createServer } from 'node:http';
import { readFile, readdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const PORT = Number(process.env.OTHER_APP_PORT ?? 8090);

/** Where the TestingIA server runs (the one that owns the greetings data). */
const TESTINGIA_URL = process.env.TESTINGIA_URL ?? 'http://127.0.0.1:8080';

/** The built greeting widget, produced by `ng build greeting-widget`. */
const WIDGET_FOLDER = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  '..',
  'frontend',
  'dist',
  'greeting-widget',
  'browser',
);

const MIME_TYPES = {
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.html': 'text/html',
};

/** Finds a built widget file by its prefix (main-*, polyfills-*, styles-*),
    whatever hash the Angular build gave it. */
async function widgetFile(prefix) {
  const files = await readdir(WIDGET_FOLDER);
  const match = files.find((file) => file.startsWith(prefix));
  return match ? path.join(WIDGET_FOLDER, match) : null;
}

async function proxyToTestingia(req, res) {
  const chunks = [];
  for await (const chunk of req) chunks.push(chunk);
  const body = chunks.length > 0 ? Buffer.concat(chunks) : undefined;
  try {
    const upstream = await fetch(`${TESTINGIA_URL}${req.url}`, {
      method: req.method,
      headers: { 'content-type': req.headers['content-type'] ?? '' },
      body,
    });
    res.writeHead(upstream.status, {
      'content-type': upstream.headers.get('content-type') ?? 'application/json',
    });
    res.end(Buffer.from(await upstream.arrayBuffer()));
  } catch {
    res.writeHead(502, { 'content-type': 'text/plain' });
    res.end(`The TestingIA server is not reachable at ${TESTINGIA_URL}. Start it first.`);
  }
}

createServer(async (req, res) => {
  const { pathname } = new URL(req.url, 'http://localhost');
  try {
    if (pathname === '/') {
      const page = await readFile(new URL('./page.html', import.meta.url));
      res.writeHead(200, { 'content-type': 'text/html' });
      res.end(page);
    } else if (pathname === '/main.js') {
      const file = await widgetFile('main-');
      if (!file) throw new Error('widget not built');
      res.writeHead(200, { 'content-type': MIME_TYPES['.js'] });
      res.end(await readFile(file));
    } else if (pathname === '/polyfills.js') {
      const file = await widgetFile('polyfills-');
      if (!file) throw new Error('widget not built');
      res.writeHead(200, { 'content-type': MIME_TYPES['.js'] });
      res.end(await readFile(file));
    } else if (pathname === '/styles.css') {
      const file = await widgetFile('styles-');
      if (!file) throw new Error('widget not built');
      res.writeHead(200, { 'content-type': MIME_TYPES['.css'] });
      res.end(await readFile(file));
    } else if (pathname.startsWith('/api/')) {
      await proxyToTestingia(req, res);
    } else {
      res.writeHead(404, { 'content-type': 'text/plain' });
      res.end('Not found');
    }
  } catch (error) {
    res.writeHead(500, { 'content-type': 'text/plain' });
    res.end(
      `Widget not available: ${error.message}. Run "scripts/build.sh" first.`,
    );
  }
}).listen(PORT, () => {
  console.log(`Other application listening on http://localhost:${PORT}`);
  console.log(`Greetings data comes from the TestingIA server at ${TESTINGIA_URL}`);
});

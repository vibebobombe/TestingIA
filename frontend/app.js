/**
 * Composition root of the frontend (the "shell").
 *
 * This is the only frontend file that knows both modules, exactly as
 * crates/app/src/main.rs is the only backend file that does. It mounts each
 * module's panel, keeps the currently chosen greeting and world, and composes
 * the displayed message — the one behavior that belongs to neither module.
 *
 * Module panels never import each other; the build script enforces this.
 */

import { mountGreetingPanel } from './greeting/greeting.js';
import { mountWorldPanel } from './world/world.js';

const messageElement = document.getElementById('message');

const state = { greeting: null, world: null };

function renderMessage() {
  const { greeting, world } = state;
  if (!greeting || !world) {
    messageElement.textContent = 'Loading…';
    return;
  }
  messageElement.textContent = `${greeting.text}, ${world.name}!`;
}

mountGreetingPanel(document.getElementById('greeting-panel'), (greeting) => {
  state.greeting = greeting;
  renderMessage();
});

mountWorldPanel(document.getElementById('world-panel'), (world) => {
  state.world = world;
  renderMessage();
});

renderMessage();

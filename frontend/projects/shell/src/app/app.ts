import { Component, computed, signal } from '@angular/core';
import { Greeting, GreetingList } from 'greeting';
import { World, WorldList } from 'world';

/**
 * Composition root of the frontend (the "shell") — the counterpart of
 * crates/app/src/main.rs on the server. This is the only frontend code that
 * knows both modules: it mounts their panels, keeps the currently chosen
 * greeting and world, and composes the displayed message, the one behavior
 * that belongs to neither module.
 */
@Component({
  selector: 'app-root',
  imports: [GreetingList, WorldList],
  templateUrl: './app.html',
  styleUrl: './app.css',
})
export class App {
  greeting = signal<Greeting | null>(null);
  world = signal<World | null>(null);

  message = computed(() => {
    const greeting = this.greeting();
    const world = this.world();
    if (!greeting || !world) {
      return 'Loading…';
    }
    return `${greeting.text}, ${world.name}!`;
  });
}

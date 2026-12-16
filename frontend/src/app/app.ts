import { Component, computed, signal } from '@angular/core';
import { Greeting } from './greeting.service';
import { GreetingList } from './greeting/greeting-list';
import { World } from './world.service';
import { WorldList } from './world/world-list';

@Component({
  selector: 'app-root',
  imports: [GreetingList, WorldList],
  templateUrl: './app.html',
  styles: [],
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

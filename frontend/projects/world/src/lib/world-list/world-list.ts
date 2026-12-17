import { Component, inject, model, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { World, WorldService } from '../world.service';

/**
 * The World module's panel: browse the worlds, choose one, add a new one.
 * It talks only to the World module's API and reports the current choice
 * upward through `worldChosen`. It never touches the other module.
 */
@Component({
  selector: 'app-world-list',
  imports: [FormsModule],
  templateUrl: './world-list.html',
  styleUrl: './world-list.css',
})
export class WorldList {
  private worldService = inject(WorldService);

  worlds = signal<World[]>([]);
  selectedId = signal<number | null>(null);
  loading = signal(true);
  error = signal<string | null>(null);

  /** Name of the world being typed, two-way bound to the input. */
  newName = model('');

  worldChosen = output<World>();

  constructor() {
    this.reload();
  }

  choose(world: World) {
    this.selectedId.set(world.id);
    this.worldChosen.emit(world);
  }

  add() {
    const name = this.newName().trim();
    if (!name) {
      return;
    }
    this.worldService.add(name).subscribe({
      next: (world) => {
        this.newName.set('');
        this.error.set(null);
        this.selectedId.set(world.id);
        this.reload();
      },
      error: (err) => this.reportFailure('add the world', err),
    });
  }

  private reload() {
    this.loading.set(true);
    this.worldService.list().subscribe({
      next: (worlds) => {
        this.worlds.set(worlds);
        this.loading.set(false);
        this.error.set(null);
        const chosen = worlds.find((w) => w.id === this.selectedId()) ?? worlds[0];
        if (chosen) {
          this.choose(chosen);
        }
      },
      error: (err) => {
        this.loading.set(false);
        this.reportFailure('load the worlds', err);
      },
    });
  }

  private reportFailure(action: string, err: unknown) {
    const reason = err instanceof Error ? err.message : 'unexpected error';
    this.error.set(`Could not ${action}: ${reason}`);
  }
}

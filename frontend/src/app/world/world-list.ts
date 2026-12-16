import { Component, inject, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { World, WorldService } from '../world.service';

@Component({
  selector: 'app-world-list',
  imports: [FormsModule],
  templateUrl: './world-list.html',
  styles: [],
})
export class WorldList {
  private worldService = inject(WorldService);

  worlds = signal<World[]>([]);
  selectedId = signal<number | null>(null);
  newName = '';

  worldChosen = output<World>();

  constructor() {
    this.reload();
  }

  choose(world: World) {
    this.selectedId.set(world.id);
    this.worldChosen.emit(world);
  }

  add() {
    const name = this.newName.trim();
    if (!name) {
      return;
    }
    this.worldService.add(name).subscribe((world) => {
      this.newName = '';
      this.worlds.update((list) => [...list, world]);
      this.choose(world);
    });
  }

  private reload() {
    this.worldService.list().subscribe((worlds) => {
      this.worlds.set(worlds);
      const chosen = worlds.find((w) => w.id === this.selectedId()) ?? worlds[0];
      if (chosen) {
        this.choose(chosen);
      }
    });
  }
}

import { Component, inject, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Greeting, GreetingService } from '../greeting.service';

@Component({
  selector: 'app-greeting-list',
  imports: [FormsModule],
  templateUrl: './greeting-list.html',
  styles: [],
})
export class GreetingList {
  private greetingService = inject(GreetingService);

  greetings = signal<Greeting[]>([]);
  selectedId = signal<number | null>(null);
  newText = '';

  greetingChosen = output<Greeting>();

  constructor() {
    this.reload();
  }

  choose(greeting: Greeting) {
    this.selectedId.set(greeting.id);
    this.greetingChosen.emit(greeting);
  }

  add() {
    const text = this.newText.trim();
    if (!text) {
      return;
    }
    this.greetingService.add(text).subscribe((greeting) => {
      this.newText = '';
      this.greetings.update((list) => [...list, greeting]);
      this.choose(greeting);
    });
  }

  private reload() {
    this.greetingService.list().subscribe((greetings) => {
      this.greetings.set(greetings);
      const chosen =
        greetings.find((g) => g.id === this.selectedId()) ?? greetings[0];
      if (chosen) {
        this.choose(chosen);
      }
    });
  }
}

import { Component, inject, model, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Greeting, GreetingService } from '../greeting.service';

/**
 * The Greeting module's panel: browse the greetings, choose one, add a new
 * one. It talks only to the Greeting module's API and reports the current
 * choice upward through `greetingChosen`. It never touches the other module.
 */
@Component({
  selector: 'app-greeting-list',
  imports: [FormsModule],
  templateUrl: './greeting-list.html',
  styleUrl: './greeting-list.css',
})
export class GreetingList {
  private greetingService = inject(GreetingService);

  greetings = signal<Greeting[]>([]);
  selectedId = signal<number | null>(null);
  loading = signal(true);
  error = signal<string | null>(null);

  /** Text of the greeting being typed, two-way bound to the input. */
  newText = model('');

  greetingChosen = output<Greeting>();

  constructor() {
    this.reload();
  }

  choose(greeting: Greeting) {
    this.selectedId.set(greeting.id);
    this.greetingChosen.emit(greeting);
  }

  add() {
    const text = this.newText().trim();
    if (!text) {
      return;
    }
    this.greetingService.add(text).subscribe({
      next: (greeting) => {
        this.newText.set('');
        this.error.set(null);
        this.selectedId.set(greeting.id);
        this.reload();
      },
      error: (err) => this.reportFailure('add the greeting', err),
    });
  }

  private reload() {
    this.loading.set(true);
    this.greetingService.list().subscribe({
      next: (greetings) => {
        this.greetings.set(greetings);
        this.loading.set(false);
        this.error.set(null);
        const chosen = greetings.find((g) => g.id === this.selectedId()) ?? greetings[0];
        if (chosen) {
          this.choose(chosen);
        }
      },
      error: (err) => {
        this.loading.set(false);
        this.reportFailure('load the greetings', err);
      },
    });
  }

  private reportFailure(action: string, err: unknown) {
    const reason = err instanceof Error ? err.message : 'unexpected error';
    this.error.set(`Could not ${action}: ${reason}`);
  }
}

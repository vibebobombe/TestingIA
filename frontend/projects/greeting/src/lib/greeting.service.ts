import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';

/** A greeting, as the Greeting module's API exposes it. */
export interface Greeting {
  id: number;
  text: string;
}

/** The Greeting module's API, from the frontend's point of view. */
@Injectable({ providedIn: 'root' })
export class GreetingService {
  private http = inject(HttpClient);

  list() {
    return this.http.get<Greeting[]>('/api/greetings');
  }

  add(text: string) {
    return this.http.post<Greeting>('/api/greetings', { text });
  }
}

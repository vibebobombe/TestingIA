import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';

export interface Greeting {
  id: number;
  text: string;
}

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

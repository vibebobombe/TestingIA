import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';

export interface World {
  id: number;
  name: string;
}

@Injectable({ providedIn: 'root' })
export class WorldService {
  private http = inject(HttpClient);

  list() {
    return this.http.get<World[]>('/api/worlds');
  }

  add(name: string) {
    return this.http.post<World>('/api/worlds', { name });
  }
}

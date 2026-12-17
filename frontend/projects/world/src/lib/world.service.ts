import { HttpClient } from '@angular/common/http';
import { inject, Injectable } from '@angular/core';

/** A world, as the World module's API exposes it. */
export interface World {
  id: number;
  name: string;
}

/** The World module's API, from the frontend's point of view. */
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

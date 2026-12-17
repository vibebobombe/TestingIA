/**
 * Public API of the World UI library.
 *
 * This file is the module's "port" in the frontend: the only surface the
 * shell may import. Everything else in this project is internal.
 */

export { WorldService } from './lib/world.service';
export type { World } from './lib/world.service';
export { WorldList } from './lib/world-list/world-list';

/**
 * Public API of the Greeting UI library.
 *
 * This file is the module's "port" in the frontend: the only surface the
 * shell may import. Everything else in this project is internal.
 */

export { GreetingService } from './lib/greeting.service';
export type { Greeting } from './lib/greeting.service';
export { GreetingList } from './lib/greeting-list/greeting-list';

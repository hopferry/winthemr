import type { Backend } from './types';
export type * from './types';

export let backend: Backend;
export async function connect(): Promise<Backend> {
  // `__MOCK__` is a build-time constant, so only one of these is ever bundled.
  backend = __MOCK__ ? (await import('./mock')).backend : (await import('./tauri')).backend;
  return backend;
}

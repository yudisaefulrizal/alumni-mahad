const listeners = new Set();

export const state = {
  user: null,
  announcements: [],
  events: [],
  programs: [],
};

export function setState(patch) {
  Object.assign(state, patch);
  listeners.forEach((fn) => fn(state));
}

export function subscribe(fn) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

const routes = new Map();
let onNotFound = null;

export function registerRoute(pattern, handler) {
  routes.set(pattern, handler);
}

export function setNotFound(handler) {
  onNotFound = handler;
}

export function navigate(path) {
  if (window.location.pathname !== path) {
    window.history.pushState({}, '', path);
  }
  resolveRoute();
}

export function resolveRoute() {
  const path = window.location.pathname || '/';
  for (const [pattern, handler] of routes.entries()) {
    if (pattern === path) {
      handler({});
      return;
    }
    if (pattern.includes(':')) {
      const pParts = pattern.split('/').filter(Boolean);
      const uParts = path.split('/').filter(Boolean);
      if (pParts.length === uParts.length) {
        const params = {};
        let match = true;
        for (let i = 0; i < pParts.length; i++) {
          if (pParts[i].startsWith(':')) {
            params[pParts[i].slice(1)] = decodeURIComponent(uParts[i]);
          } else if (pParts[i] !== uParts[i]) {
            match = false;
            break;
          }
        }
        if (match) {
          handler(params);
          return;
        }
      }
    }
  }
  if (onNotFound) onNotFound();
}

window.addEventListener('popstate', resolveRoute);

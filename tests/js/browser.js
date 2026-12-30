// What the modules of the page touch as they load. Import before them.

const stored = new Map();

/** Every question asked to the app, as `[command, arguments]`. */
export const asked = [];

const globals = {
  window: {
    __TAURI__: {
      event: { listen: async () => () => {} },
      core: {
        invoke: async (command, given) => {
          asked.push([command, given]);
          return false;
        },
      },
    },
  },
  localStorage: {
    getItem: (key) => stored.get(key) ?? null,
    setItem: (key, value) => stored.set(key, value),
    removeItem: (key) => stored.delete(key),
  },
  navigator: { language: "en-GB" },
  matchMedia: () => ({ matches: false, addEventListener() {} }),
  addEventListener() {},
  document: { getElementById: () => null, querySelectorAll: () => [] },
  CSS: { escape: (value) => value },
};

for (const [name, value] of Object.entries(globals)) {
  Object.defineProperty(globalThis, name, { value, configurable: true });
}

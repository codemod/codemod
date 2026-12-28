// Keeps the ids of running timers, for `codemod.clearTimers`.
(() => {
  const g = globalThis;
  if (typeof g.setTimeout !== "function") return;
  const live = new Set();
  const { setTimeout, setInterval, setImmediate, clearTimeout, clearInterval } = g;
  const once = (start) =>
    function (callback, ...rest) {
      if (typeof callback !== "function") return start(callback, ...rest);
      let id;
      id = start(
        function (...args) {
          live.delete(id);
          return callback.apply(this, args);
        },
        ...rest,
      );
      live.add(id);
      return id;
    };
  g.setTimeout = once(setTimeout);
  g.setImmediate = once(setImmediate);
  g.setInterval = function (callback, ...rest) {
    const id = setInterval(callback, ...rest);
    live.add(id);
    return id;
  };
  g.clearTimeout = (id) => {
    live.delete(id);
    return clearTimeout(id);
  };
  g.clearInterval = (id) => {
    live.delete(id);
    return clearInterval(id);
  };
  Object.defineProperty(g, Symbol.for("codemod.clearTimers"), {
    value: () => {
      for (const id of live) clearTimeout(id);
      live.clear();
    },
  });
})();

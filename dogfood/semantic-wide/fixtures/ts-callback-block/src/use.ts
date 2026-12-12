import { App } from "./a.ts";

new App().group("/v1", (app) => { return app.decorate("a"); });
new App().guard((app) => {
  const n = 1;
  return app
    .decorate("b");
});
new App().decorate("x").group("/v2", (app) => {
  // @ts-expect-error
  app.nope;
  return app.decorate("c");
});
new App().use((app) => { app.decorate("d"); });
new App().decorate("y").group("/v3", (app) => app.decorate("e"));
const base = new App().decorate("z");
base.group("/v4", (app) => app.decorate("f"));
const plain = new App();
plain.group("/v5", (app) => app.decorate("g"));
const typed: App<{ x: 1 }> = new App();
typed.group("/v6", (app) => app.decorate("h"));

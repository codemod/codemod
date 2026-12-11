import { App } from "./a.ts";

new App().group("/v1", (app) => app.decorate("a"));
new App().guard((app) => app.decorate("b"));
new App().use((app) => app.decorate("c"));
new App().use(async (app) => app.decorate("d"));
new App().group("/v1", (app: App) => app.decorate("e"));

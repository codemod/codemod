import { App, Plain } from "./a.ts";

const app = new App();
app.register(1);
app.base();
new Plain().register(2);

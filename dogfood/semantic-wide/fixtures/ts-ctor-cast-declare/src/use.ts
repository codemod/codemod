import { App, App2, make } from "./a.ts";

const app = new App();
app.register(1);
new App2().register(2);
make().register(3);
import { App3 } from "./a.ts";

const app3 = new App3();
app3.register(4);

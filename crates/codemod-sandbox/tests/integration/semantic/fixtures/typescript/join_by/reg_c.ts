import { handler as aliased } from "./handlers/a";
import { register } from "./bus";

register(aliased);

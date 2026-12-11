import { createRequire } from "node:module";
const require = createRequire(import.meta.url);

process.env.DEBUG = "app";
const debug = require("debug");

export default debug("app");

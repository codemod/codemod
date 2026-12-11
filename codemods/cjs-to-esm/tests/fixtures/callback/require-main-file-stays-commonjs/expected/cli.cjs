#!/usr/bin/env node
const run = require("./index.js").default;

if (require.main === module) {
  run();
}

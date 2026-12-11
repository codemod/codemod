const { readFile, writeFile: write } = require("node:fs/promises");

readFile("a").then((text) => write("b", text));

import { readFile, writeFile as write } from "node:fs/promises";

readFile("a").then((text) => write("b", text));

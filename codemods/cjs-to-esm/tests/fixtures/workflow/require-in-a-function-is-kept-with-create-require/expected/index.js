import { createRequire } from "node:module";
const require = createRequire(import.meta.url);

function loadPlugin(name) {
  return require(`./plugins/${name}`);
}

function loadDefault() {
  return require("./plugin.js").default;
}

export default { loadPlugin, loadDefault };
export { loadPlugin, loadDefault };

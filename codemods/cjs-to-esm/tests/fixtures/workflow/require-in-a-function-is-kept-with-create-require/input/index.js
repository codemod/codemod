function loadPlugin(name) {
  return require(`./plugins/${name}`);
}

function loadDefault() {
  return require("./plugin");
}

module.exports = { loadPlugin, loadDefault };

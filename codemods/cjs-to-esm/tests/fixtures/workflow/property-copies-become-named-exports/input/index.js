function parse(text) {
  return text.split("\n");
}

function config() {
  return parse("");
}

const api = { parse, config };

module.exports.parse = api.parse;
module.exports = api;
module.exports.config = api.config;

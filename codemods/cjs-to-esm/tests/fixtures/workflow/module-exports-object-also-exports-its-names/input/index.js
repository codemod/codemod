function parse(text) {
  return JSON.parse(text);
}

function stringify(value) {
  return JSON.stringify(value);
}

module.exports = { parse, stringify };

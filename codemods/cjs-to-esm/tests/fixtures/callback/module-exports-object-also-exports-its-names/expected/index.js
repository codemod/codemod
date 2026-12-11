function parse(text) {
  return JSON.parse(text);
}

function stringify(value) {
  return JSON.stringify(value);
}

export default { parse, stringify };
export { parse, stringify };

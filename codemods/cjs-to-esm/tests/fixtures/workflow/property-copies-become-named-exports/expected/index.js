function parse(text) {
  return text.split("\n");
}

function config() {
  return parse("");
}

const api = { parse, config };

export default api;
export { parse, config };

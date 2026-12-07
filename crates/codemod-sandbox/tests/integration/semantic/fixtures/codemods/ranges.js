// Checks that a node's range is what the docs say: `index` a UTF-8 byte
// offset into the file, `line` and `column` 0-based, the column counted in
// characters (code points) from the line's start. `file.text` and
// `node.text()` are JS strings (UTF-16), so the byte offsets are turned
// into string indexes first, as `applyEdits` from @jssg/utils does.

// The string index in `text` of the UTF-8 byte offset `byte`.
function stringIndex(text, byte) {
  let bytes = 0;
  let index = 0;
  while (bytes < byte && index < text.length) {
    const point = text.codePointAt(index);
    bytes += point < 0x80 ? 1 : point < 0x800 ? 2 : point < 0x10000 ? 3 : 4;
    index += point > 0xffff ? 2 : 1;
  }
  if (bytes !== byte) throw new Error(`byte ${byte} is inside a character`);
  return index;
}

function checkPosition(text, position, what) {
  const index = stringIndex(text, position.index);
  const before = text.slice(0, index);
  const line = before.split("\n").length - 1;
  const column = [...before.slice(before.lastIndexOf("\n") + 1)].length;
  if (position.line !== line || position.column !== column) {
    throw new Error(
      `${what}: line ${position.line}, column ${position.column}; expected ${line}, ${column}`,
    );
  }
  return index;
}

// The text the node's range covers in its file, after checking the range.
export function spelled(node) {
  const text = node.getRoot().root().text();
  const { start, end } = node.range();
  const from = checkPosition(text, start, "start of " + JSON.stringify(node.text()));
  const to = checkPosition(text, end, "end of " + JSON.stringify(node.text()));
  const sliced = text.slice(from, to);
  if (sliced !== node.text()) {
    throw new Error(
      `range covers ${JSON.stringify(sliced)}, node is ${JSON.stringify(node.text())}`,
    );
  }
  return sliced;
}

// `file:text` for a node, its file by name.
export const at = (node) => node.getRoot().filename().split("/").pop() + ":" + spelled(node);

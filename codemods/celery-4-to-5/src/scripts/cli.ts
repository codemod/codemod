import type { FileCallback } from "codemod/workflow";
import type { Change } from "./python.ts";

// Celery 5's sub-commands; `multi` is left out, since it passes `-A` on to the workers it starts.
const SUBCOMMANDS =
  "worker|beat|events|inspect|control|status|purge|result|call|shell|list|graph|migrate|amqp|logtool|report|upgrade|flower";

// Options of the `celery` command itself since Celery 5. They were accepted anywhere in Celery 4;
// in Celery 5 a sub-command rejects them.
const WITH_VALUE = [
  "-A",
  "--app",
  "-b",
  "--broker",
  "--result-backend",
  "--loader",
  "--config",
  "--workdir",
];
const FLAGS = ["-q", "--quiet", "-C", "--no-color", "--skip-checks"];

const SPACE = String.raw`(?:[ \t]|\\\n)+`;
const VALUE = String.raw`(?:"[^"\n]*"|'[^'\n]*'|[^\s"'\x60;&|()\\]+)`;
const SHORT = WITH_VALUE.filter((o) => o.length === 2)
  .map((o) => o[1])
  .join("");
const LONG = WITH_VALUE.filter((o) => o.length > 2)
  .map((o) => o.slice(2))
  .join("|");
const FLAG = FLAGS.map((f) => f.replace(/^-+/, (d) => d)).join("|");

// One global option after the sub-command, with the space before it.
const OPTION = new RegExp(
  String.raw`${SPACE}(-[${SHORT}](?:${SPACE}|(?=[^\s-]))${VALUE}|--(?:${LONG})(?:=|${SPACE})${VALUE}|(?:${FLAG})(?=[\s;&|"'\x60)]|$))`,
  "g",
);

const COMMAND = new RegExp(
  String.raw`(^|[\s"'\x60=(/;&|])celery([ \t]+)(${SUBCOMMANDS})(?=[\s"'\x60;&|)]|$)`,
  "gm",
);
const JSON_COMMAND = new RegExp(String.raw`"celery"(\s*,\s*)"(${SUBCOMMANDS})"`, "g");
const JSON_OPTION = new RegExp(
  String.raw`(\s*,\s*)("(?:-[${SHORT}]|--(?:${LONG}))"\s*,\s*"[^"\n]*"|"(?:-[${SHORT}][^"\s-][^"\n]*|--(?:${LONG})=[^"\n]*|${FLAG})")`,
  "g",
);

/** Where the command ends: a line end without `\`, `;`, `&&`, `||`, `|` or a closing quote. */
function commandEnd(text: string, from: number, quote: string | undefined): number {
  for (let i = from; i < text.length; i++) {
    const c = text[i]!;
    if (c === "\\" && text[i + 1] === "\n") {
      i++;
      continue;
    }
    if (c === "\n" || c === ";" || c === "&" || c === "|" || c === "#") return i;
    if (quote && c === quote) return i;
    if (c === '"' || c === "'") {
      const close = text.indexOf(c, i + 1);
      if (close < 0) return i;
      i = close;
    }
  }
  return text.length;
}

interface Move {
  start: number;
  end: number;
  insertAt: number;
  insertText: string;
}

/** Removes an option alone on a continuation line together with its line. */
function widen(text: string, start: number, end: number): [number, number] {
  const lineStart = text.lastIndexOf("\n", start - 1) + 1;
  const rest = /^[ \t]*\\\n/.exec(text.slice(end));
  if (rest && !text.slice(lineStart, start).trim() && /^\s*-/.test(text.slice(start, end)))
    return [lineStart, end + rest[0].length];
  return [start, end];
}

/** `celery worker -A proj` becomes `celery -A proj worker`, in scripts, Procfiles and Dockerfiles. */
const cliOrder: FileCallback<Change[]> = (file) => {
  const text = file.text;
  if (!/celery/.test(text)) return;
  const moves: Move[] = [];
  const changes: Change[] = [];
  const lineAt = (index: number) => text.slice(0, index).split("\n").length;

  for (const match of text.matchAll(COMMAND)) {
    const celeryEnd = match.index + match[1]!.length + "celery".length;
    const subStart = celeryEnd + match[2]!.length;
    const before = text.slice(
      text.lastIndexOf("\n", match.index) + 1,
      match.index + match[1]!.length,
    );
    const quote = /(["'])[^"']*$/.exec(before)?.[1];
    const end = commandEnd(text, subStart + match[3]!.length, quote);
    const segment = text.slice(subStart + match[3]!.length, end);
    const options = [...segment.matchAll(OPTION)];
    if (!options.length) continue;
    const offset = subStart + match[3]!.length;
    const moved = options.map((o) => o[1]!.replace(new RegExp(SPACE, "g"), " "));
    for (const option of options) {
      const [start, stop] = widen(
        text,
        offset + option.index,
        offset + option.index + option[0].length,
      );
      moves.push({ start, end: stop, insertAt: -1, insertText: "" });
    }
    moves.push({
      start: celeryEnd,
      end: celeryEnd,
      insertAt: celeryEnd,
      insertText: ` ${moved.join(" ")}`,
    });
    changes.push({ rule: "celery <command> -A → celery -A <command>", line: lineAt(subStart) });
  }

  for (const match of text.matchAll(JSON_COMMAND)) {
    const celeryEnd = match.index + '"celery"'.length;
    const offset = match.index + match[0].length;
    const close = text.indexOf("]", offset);
    if (close < 0) continue;
    const options = [...text.slice(offset, close).matchAll(JSON_OPTION)];
    if (!options.length) continue;
    const separator = match[1]!;
    for (const option of options) {
      moves.push({
        start: offset + option.index,
        end: offset + option.index + option[0].length,
        insertAt: -1,
        insertText: "",
      });
    }
    const moved = options.map((o) => o[2]!.replace(/"\s*,\s*"/, `"${separator}"`)).join(separator);
    moves.push({
      start: celeryEnd,
      end: celeryEnd,
      insertAt: celeryEnd,
      insertText: `${separator}${moved}`,
    });
    changes.push({ rule: "celery <command> -A → celery -A <command>", line: lineAt(match.index) });
  }

  if (!moves.length) return;
  let out = text;
  for (const move of [...moves].sort((a, b) => b.start - a.start || b.end - a.end)) {
    out = out.slice(0, move.start) + move.insertText + out.slice(move.end);
  }
  if (out !== text) file.write(out, { check: false });
  return changes;
};

export default cliOrder;

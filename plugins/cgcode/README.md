# cgcode

Lets coding agents read and search public GitHub repositories under
`~/cgcode/github.com/<owner>/<repo>` without cloning them. A hook runs `codemod proxy --hook` before
each shell command, file read and search, fetches from Codemod Grep what that call reads, and
refuses edits under `~/cgcode`. The `cgcode` skill tells the agent the folder is there.

Every harness needs the `codemod` CLI on the `PATH` the agent starts with. The hooks start it only
for calls that name `~/cgcode`. If it is missing, or too old to have `codemod proxy`, those calls
are refused with a message saying so, instead of running on empty folders. Every other call runs
as usual.

## Claude Code

```bash
claude plugin marketplace add codemod/codemod
claude plugin install cgcode@codemod
```

Or, inside Claude Code: `/plugin install cgcode --marketplace codemod/codemod`.

## Codex

```bash
codex plugin marketplace add codemod/codemod
codex plugin add cgcode@codemod
```

Codex runs a new hook only after you trust it: open `/hooks` in Codex and approve the cgcode hook.

## Gemini CLI

From a checkout of this repository:

```bash
cp -RL plugins/cgcode/gemini ~/.gemini/extensions/cgcode
```

## Cursor

Merge [`cursor/hooks.json`](cursor/hooks.json) into `~/.cursor/hooks.json`, and copy
[`skills/cgcode`](skills/cgcode) to `~/.cursor/skills/`.

## OpenCode

Copy [`opencode/cgcode.js`](opencode/cgcode.js) to `~/.config/opencode/plugins/`, and
[`skills/cgcode`](skills/cgcode) to `~/.config/opencode/skills/`.

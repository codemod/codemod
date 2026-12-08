# cgcode

Lets coding agents read and search public GitHub repositories under
`~/cgcode/github.com/<owner>/<repo>` without cloning them. A hook runs `codemod proxy --hook` before
each shell command, file read and search, fetches from Codemod Grep what that call reads, and
refuses edits under `~/cgcode`. The `cgcode` skill tells the agent the folder is there.

Every harness needs the `codemod` CLI on `PATH`. Without it, or with a version that has no
`--hook`, the hooks do nothing and the agent's tools run as usual.

## Claude Code

```bash
claude plugin marketplace add codemod-com/codemod
claude plugin install cgcode@codemod
```

Or, inside Claude Code: `/plugin install cgcode --marketplace codemod-com/codemod`.

## Codex

```bash
codex plugin marketplace add codemod-com/codemod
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

---
name: cgcode
description: Read and search the source of public GitHub repositories without cloning them, under ~/cgcode/github.com/<owner>/<repo>. Use whenever you need code from a repository that is not in the workspace (how a library implements something, how projects use an API, examples across many repositories), and before reaching for git clone, curl to raw.githubusercontent.com or a web search for source code.
---

# Public code under ~/cgcode

`~/cgcode/github.com/<owner>/<repo>` holds the public GitHub repositories that Codemod Grep has
indexed. It looks like a folder of clones, but nothing is downloaded ahead of time: when a tool is
about to read a path there, `codemod proxy` fetches what that tool needs from the index first. So
use your ordinary tools on it, with ordinary paths:

```bash
rg -n "createMiddleware" ~/cgcode/github.com/honojs/hono/src
cat ~/cgcode/github.com/expressjs/express/lib/router/index.js
ls ~/cgcode/github.com/tokio-rs
ast-grep -p 'defineComponent($$$)' ~/cgcode/github.com/vuejs/core/packages
```

Your Read, Grep and Glob tools work there too.

## Search everything at once

A search of the whole folder searches the whole index, without filling the disk:

```bash
rg -l "fetchEventSource\(" ~/cgcode/github.com
rg -n "sqlx::query_as!" ~/cgcode/github.com --type rust
```

A search like this stops after about 2,000 matching files or 60 seconds and says so. Start broad
to find where something is used, then search the repositories that matter one by one.

## What to expect

- **Read-only.** Edits and writes under `~/cgcode` are refused. Copy a file into your own working
  directory to change it.
- **One commit.** Each repository is at the commit that was indexed, not necessarily the latest.
  There is no `.git` directory, so `git log` and `git blame` do not work there.
- **Indexed files only.** Hidden paths (`.github/`, dotfiles) and large or binary files are not in
  the index. A repository that is not indexed is empty. `ls ~/cgcode/github.com/<owner>` lists the
  indexed repositories of that owner.
- **Listing the top levels.** `ls ~/cgcode/github.com` shows only what has been fetched so far, not
  the whole index.
- **Listings first, contents on demand.** `ls`, `find` and Glob fill in names, and the files they
  show stay empty until something reads them. Read a file (or `cat` it) to get its content. `wc`,
  `du` and file sizes are not meaningful until then.
- **Sent to Codemod Grep.** Patterns and paths you use under `~/cgcode` go to grep.codemod.com.
  Don't put secrets in them.
- **Slow sometimes.** The first read of a repository, or a broad search, may take several seconds.

## Without the hook

If a command run in a shell does not see the files (for example in a script, or where this
plugin's hook is not installed), put `codemod proxy` in front of it:

```bash
codemod proxy rg -n "TODO" ~/cgcode/github.com/acme/web
```

`CODEMOD_REPOS_DIR` moves the folder elsewhere.

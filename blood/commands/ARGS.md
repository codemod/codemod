# Arguments of these commands

The help is what the real CLI (2.2.0) prints. None of the arguments reads an environment variable through clap, conflicts with another or has a value name other than shown; the variables below are read by the commands. `-v, --verbose` and `--disable-analytics` belong to the whole CLI (`global = true`). `-V` is not accepted by these commands.

## `codemod login`

Blood: `commands.Login { registry, scope, api_key, format }`

- `--registry`: without it, `CODEMOD_REGISTRY_URL` or `default_registry` of `config.json`. An empty value counts as given.
- Browser login needs a terminal on standard input and standard error, and `CI` unset, empty, `0` or `false`. `--api-key` needs neither.
- Exit 0; 1 with the error on standard error. With `--format json` the status object is printed also when browser login is refused.

```text
$ codemod login --help
Login to a registry

Usage: codemod login [OPTIONS]

Options:
      --registry <REGISTRY>  Registry URL
      --scope <SCOPE>        Organization or user scope for publishing
      --api-key <API_KEY>    API key for authentication (alternative to OAuth flow)
      --format <FORMAT>      Output format [default: text] [possible values: text, json]
  -v, --verbose              Verbose output
      --disable-analytics    Disable telemetry
  -h, --help                 Print help
```

## `codemod logout`

Blood: `commands.Logout { registry, all }`

- `--registry`: as for `login`.
- Exit 0, also when nobody was signed in.

```text
$ codemod logout --help
Logout from a registry

Usage: codemod logout [OPTIONS]

Options:
      --registry <REGISTRY>  Registry URL to logout from
      --all                  Logout from all registries
  -v, --verbose              Verbose output
      --disable-analytics    Disable telemetry
  -h, --help                 Print help
```

## `codemod whoami`

Blood: `commands.Whoami { registry, detailed, format }`

- `--registry`: as for `login`.
- Exit 1 when nobody is signed in; the text or JSON still goes to standard output.

```text
$ codemod whoami --help
Show current authentication status

Usage: codemod whoami [OPTIONS]

Options:
      --registry <REGISTRY>  Registry URL to check
      --detailed             Show detailed information including token scopes
      --format <FORMAT>      Output format [default: text] [possible values: text, json]
  -v, --verbose              Verbose output
      --disable-analytics    Disable telemetry
  -h, --help                 Print help
```

## `codemod telemetry`

Blood: `commands.Telemetry { On, Off, Status }`

- `.run(opted_out)`: `opted_out` is `--disable-analytics` (also among trailing arguments), `DO_NOT_TRACK` set to anything but empty, `0` or `false`, or `DISABLE_ANALYTICS` set to `true` or `1`.
- Runs before telemetry starts and before the telemetry notice.

```text
$ codemod telemetry --help
Manage CLI telemetry preferences

Usage: codemod telemetry [OPTIONS] <COMMAND>

Commands:
  on      Enable telemetry for this installation
  off     Disable telemetry for this installation
  status  Show whether telemetry is enabled
  help    Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

```text
$ codemod telemetry on --help
Enable telemetry for this installation

Usage: codemod telemetry on [OPTIONS]

Options:
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

```text
$ codemod telemetry off --help
Disable telemetry for this installation

Usage: codemod telemetry off [OPTIONS]

Options:
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

```text
$ codemod telemetry status --help
Show whether telemetry is enabled

Usage: codemod telemetry status [OPTIONS]

Options:
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

## `codemod cache`

Blood: `commands.Cache { Info, List { detailed }, Clear { package, all }, Prune { max_age, dry_run } }`

- `--max-age` is a `u32`. `clear` with both `PACKAGE` and `--all` clears that package only (see `cache.blood`).
- The cache is `<data dir>/codemod/cache/packages`.

```text
$ codemod cache --help
Manage package cache

Usage: codemod cache [OPTIONS] <COMMAND>

Commands:
  info   Show cache information and statistics
  list   List cached packages
  clear  Clear cache for specific package
  prune  Prune old or unused cache entries
  help   Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

```text
$ codemod cache info --help
Show cache information and statistics

Usage: codemod cache info [OPTIONS]

Options:
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

```text
$ codemod cache list --help
List cached packages

Usage: codemod cache list [OPTIONS]

Options:
      --detailed           Show package details
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

```text
$ codemod cache clear --help
Clear cache for specific package

Usage: codemod cache clear [OPTIONS] [PACKAGE]

Arguments:
  [PACKAGE]  Package name (e.g., @org/package or package)

Options:
      --all                Clear all cached packages
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

```text
$ codemod cache prune --help
Prune old or unused cache entries

Usage: codemod cache prune [OPTIONS]

Options:
      --max-age <MAX_AGE>  Maximum age in days to keep [default: 30]
      --dry-run            Dry run - show what would be removed
  -v, --verbose            Verbose output
      --disable-analytics  Disable telemetry
  -h, --help               Print help
```

## `codemod search`

Blood: `commands.Search { query, language, framework, category, size, from, scope, registry, format }`

- `--size` and `--from` are `u32`.
- `--registry`: as for `login`.

```text
$ codemod search --help
Search for packages in the registry

Usage: codemod search [OPTIONS] [QUERY]

Arguments:
  [QUERY]  Search query

Options:
      --language <LANGUAGE>    Filter by programming language
      --framework <FRAMEWORK>  Filter by framework
      --category <CATEGORY>    Filter by category
      --size <SIZE>            Number of results to return [default: 20]
      --from <FROM>            Pagination offset [default: 0]
      --scope <SCOPE>          Filter by organization scope
      --registry <REGISTRY>    Registry URL
      --format <FORMAT>        Output format [default: table] [possible values: table, json, yaml]
  -v, --verbose                Verbose output
      --disable-analytics      Disable telemetry
  -h, --help                   Print help
```

## `codemod unpublish`

Blood: `commands.Unpublish { package, version, force, registry, dry_run, yes }`

- `--registry`: as for `login`.
- Without `--yes` it asks, and fails when it cannot (see `login` for when that is).

```text
$ codemod unpublish --help
Unpublish a package from the registry

Usage: codemod unpublish [OPTIONS] <PACKAGE>

Arguments:
  <PACKAGE>  Package name (e.g., @org/package or package)

Options:
      --version <VERSION>    Specific version to unpublish (if not provided, requires --force to unpublish all)
      --force                Force unpublish all versions of the package
      --registry <REGISTRY>  Target registry URL
      --dry-run              Show what would be unpublished without actually doing it
  -y, --yes                  Unpublish without asking for confirmation (needed when there is no terminal to ask on)
  -v, --verbose              Verbose output
      --disable-analytics    Disable telemetry
  -h, --help                 Print help
```

## `codemod proxy`

Blood: `commands.Proxy { hook, command }`

- Hidden from `codemod --help`.
- `COMMAND` is required unless `--hook` is given, takes one or more values, takes everything after the first one as it is (`trailing_var_arg`), and may start with a hyphen.
- `--hook` also takes `codex`, a hidden alias of `claude`.
- `.run(opted_out)`: as for `telemetry`.
- Environment: `CODEMOD_REPOS_DIR` (the mirror, instead of `~/cgcode`), `CLAUDECODE=1` (the caller is Claude Code), and those of `grep_proxy` for the index.
- Runs before telemetry starts; nothing else of the CLI may print, and automatic updates do not run.
- Exit: the tool's own code; 2 when filling the mirror failed; 127 when the tool cannot be started; 0 for every hook answer.

```text
$ codemod proxy --help
Run a search tool on repositories indexed by Codemod Grep (experimental)

Usage: codemod proxy [OPTIONS] [COMMAND]...

Arguments:
  [COMMAND]...
          The tool to run with its own arguments, e.g. `rg -n TODO ~/cgcode/github.com/acme/web`

Options:
      --hook <HARNESS>
          Answer a coding agent's tool hook instead of running a tool: read the tool call on stdin, fetch what it reads below the mirror, and refuse writes to the mirror

          Possible values:
          - claude:   Claude Code and Codex `PreToolUse`, which share one format
          - cursor:   Cursor `beforeShellExecution`, `beforeReadFile` and `preToolUse`
          - gemini:   Gemini CLI `BeforeTool`
          - opencode: The Codemod OpenCode plugin's `tool.execute.before`

  -v, --verbose
          Verbose output

      --disable-analytics
          Disable telemetry

  -h, --help
          Print help (see a summary with '-h')
```

## Without a command of their own

- `commands.show_notice(args, opted_out)`: once per installation, before the other commands (not `telemetry`, `proxy`, `mcp`, `self-update`, `workflow harness`); `args` are all arguments of the process.
- `commands.SkillFormat { Logs, Table, Json, Yaml }`: `--format` of the commands that install skills; those declare it.

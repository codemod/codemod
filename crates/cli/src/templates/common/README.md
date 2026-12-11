# {name}

{description}

## Run

Run it on a Git repository, so you can review and undo its changes with `git diff`:

```bash
# From the registry, once published
npx codemod {name} --target path/to/repo

# Or from this directory: a dry run first, then for real
codemod workflow run -w {workflow} --target path/to/repo --dry-run
codemod workflow run -w {workflow} --target path/to/repo
```

## Usage

Document the exact migration this codemod performs before publishing. At minimum, cover:

- The concrete syntax or API patterns it rewrites
- The file types or paths it targets
- Important preserve/no-op cases and exclusions

## Development

```bash
# Test the transformation
{test_command}

# Validate the workflow
codemod workflow validate -w {workflow}

# Publish to registry
codemod login
codemod publish
```

## License

{license}

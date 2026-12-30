# CLI changelog notes

Add a file here in any PR that changes something CLI users will notice. The
**Version Bump** workflow turns the files into dated entries in `CHANGELOG.md`
and the [docs changelog](../docs/community/workflows/changelog.mdx), then
deletes them. Don't edit those two for a new change.

Name the file `<short-name>.<kind>.md`, where `<kind>` is `breaking`, `feature`
or `fix`. Write one entry, as MDX, with docs links starting at `/`:

```md
**A run says which parameters it was not given.** `codemod <package>` lists them with their types and defaults. See [Parameters](/community/workflows/reference#parameters).
```

A `feat`, `fix` or `perf` commit under `crates/` without a note is listed by its
commit title.

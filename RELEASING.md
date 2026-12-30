# Releasing the Codemod CLI

This is the maintainer procedure for publishing the `codemod` CLI to npm and
GitHub. The root `README.md` and `CONTRIBUTING.md` point here. Agents should
follow this file rather than inventing a release PR title.

The **Auto: publish other npm packages** workflow is Changesets for packages
such as `@jssg/utils`. It runs when a `main` push changes a changeset, one of
those packages or the root dependencies. It does **not** publish `codemod` or the
`@codemod.com/cli-*` platform packages. Those names are ignored in
`.changeset/config.json`.

## Release

**Run: Release CLI** is the only workflow to run. The ones named **Test: …** and
**Auto: …** run by themselves. **Test: published CLI** runs inside Release CLI; run
it by hand only to re-check a version that is already on npm.

1. Check that CI is green on `main`.
2. Open [**Run: Release CLI**](https://github.com/codemod/codemod/actions/workflows/cargo-release.yml),
   click **Run workflow** and enter the new version, such as `2.2.4`. Or:

```bash
gh workflow run cargo-release.yml --ref main -f version=X.Y.Z
```

   Approve the `production` job if GitHub asks.

The run tags the commit `codemod-cli@X.Y.Z`, builds the seven platform binaries
and publishes all eight npm packages. Once npm has them, it:

- creates the GitHub release, which script installs follow
- runs the smoke test
- for a release to `latest`, opens a PR that adds the dated entry to the
  changelog and sets the version in `Cargo.toml`. Edit the entry there if you
  want better wording. Merging it publishes nothing.

### Changelog

There is one changelog, `docs/changelog.mdx`. The docs site shows it.
`CHANGELOG.md` points people to [docs.codemod.com/changelog](https://docs.codemod.com/changelog),
because GitHub does not render that MDX file.
An entry lists the `feat`, `fix` and `perf` commits that touch `crates/` since
the last release in the changelog, by title, so write PR titles for CLI users. Use full `https://` links in it: relative ones
work in only one of the two places.

### When a run fails

- **Before npm publishing:** fix the cause and run the workflow again with the
  same version. The tag moves to the new commit.
- **After npm publishing:** use **Re-run failed jobs**, which GitHub allows for
  30 days. A re-run uses the workflow as it was, so if the GitHub release step
  itself needs a fix, or the 30 days are over, create the release by hand from
  that run's binaries, on an up-to-date `main`:

```bash
version=X.Y.Z
gh run download RELEASE_CLI_RUN_ID --dir artifacts # or from npm, see below
bash .github/scripts/cli-release-assets.sh "$version" artifacts install-assets
node .github/scripts/cli-changelog.mjs notes "$version" > release-notes.md
gh release create "codemod-cli@$version" --verify-tag --title "codemod-cli@$version" \
  --notes-file release-notes.md --latest=false \
  artifacts/*-{gnu,musl,darwin,msvc}/* install-assets/*
bash .github/scripts/promote-cli.sh "$version" # only if npm's latest is this version
```

  GitHub deletes a run's binaries after 90 days. The npm packages hold the same
  files, so if they are gone, replace the `gh run download` line with:

```bash
# A failed download removes artifacts/, so the next command stops too.
(
set -o pipefail
while read -r platform target binary; do
  file=codemod
  [[ "$platform" == win32-* ]] && file=codemod.exe
  mkdir -p "artifacts/$target"
  curl -fsSL "https://registry.npmjs.org/@codemod.com/cli-$platform/-/cli-$platform-$version.tgz" |
    tar -xzO "package/$file" > "artifacts/$target/$binary" || exit 1
done <<'EOF'
darwin-arm64 aarch64-apple-darwin codemod-darwin-aarch64
darwin-x64 x86_64-apple-darwin codemod-darwin-x86_64
linux-arm64-gnu aarch64-unknown-linux-gnu codemod-linux-aarch64-gnu
linux-arm64-musl aarch64-unknown-linux-musl codemod-linux-aarch64-musl
linux-x64-gnu x86_64-unknown-linux-gnu codemod-linux-x86_64-gnu
linux-x64-musl x86_64-unknown-linux-musl codemod-linux-x86_64-musl
win32-x64-msvc x86_64-pc-windows-msvc codemod-windows-x86_64.exe
EOF
) || rm -rf artifacts
```

## Versions and npm tags

To release from another branch, choose it under **Use workflow from**, or set
`ref` in the commands below. The branch must contain these workflows.

```bash
ref='RELEASE_BRANCH'
```

Release CLI publishes the seven platform packages **before** the
`codemod` wrapper. It publishes all eight packages at the same version and under
the same tag, which it decides from the version (`.github/scripts/release-route.sh`):

| Version | npm tag |
|---|---|
| 2.x or later, stable (`2.1.1`, `2.2.0`, `3.0.0`) | `latest` |
| 2.x or later, stable, older than the current `latest` (`2.0.9` after `2.1.0`) | `maintenance-<major>.<minor>` |
| 2.x or later, prerelease (`2.0.0-rc.1`, `2.1.0-alpha.1`) | `alpha` |
| 1.18.x patch (`1.18.8`) | `v1` |
| 1.18.x prerelease | `alpha` |

A stable 2.x release becomes `latest` on npm and the latest release on GitHub as
soon as it is published, so npm and script installs get it together. The
workflow reads npm's current `latest` first, so `latest` never moves backwards:
an older 2.x patch goes to its `maintenance-<major>.<minor>` tag. Prereleases and
1.x never become `latest`. `next` is no longer published to and stays on the
version it points to. Any other version, one that is already on npm, or one that
skips ahead of `latest` by more than one minor or major version, fails before
anything is built or published. Check a version's route locally with
`NPM_LATEST="$(npm view codemod dist-tags.latest)" bash .github/scripts/release-route.sh <version>`.

The platform packages are:

- `@codemod.com/cli-darwin-arm64`
- `@codemod.com/cli-darwin-x64`
- `@codemod.com/cli-linux-x64-gnu`
- `@codemod.com/cli-linux-arm64-gnu`
- `@codemod.com/cli-linux-x64-musl`
- `@codemod.com/cli-linux-arm64-musl`
- `@codemod.com/cli-win32-x64-msvc`

The wrapper pins its optional platform dependencies to exact versions. Promotion,
rollback, and the initial `v1` tag change **only the wrapper tag**. Leave the
platform tags alone: a wrapper installed via `latest`, `alpha`, or `v1`
fetches its platform package by version, not tag.

## Publish an alpha

Set `version` to a fresh prerelease. Don't reuse a published version.

```bash
version=2.0.0-alpha.10
gh workflow run cargo-release.yml --ref "$ref" -f version="$version"
```

After Release CLI succeeds, verify `alpha` points to that version and smoke-test it:

```bash
test "$(npm view codemod dist-tags.alpha)" = "$version" &&
  gh workflow run release-smoke.yml --ref "$ref" -f version="$version"
```

## Publish 2.0.0 to `next`

This section and the soak, `v1` and promotion sections below record the 2.0.0
launch, when 2.0.0 went to `next` before `latest`; `next` is no longer
published to.

Before starting, record the currently shipped 1.18.x `latest` in the release
tracking issue as the rollback version. Check that repository health and docs
validation pass and review the upgrade notes.

```bash
npm view codemod dist-tags
version=2.0.0
# The dist-tag input existed until 2.2.3.
gh workflow run cargo-release.yml --ref "$ref" -f version="$version" -f dist-tag=next
```

## Soak for at least one week

Start the clock when public npm shows `next` pointing to 2.0.0, after all eight
packages have published. Record the UTC start time and earliest promotion time
(at least seven full days later).

```bash
npm view codemod dist-tags
npm view codemod@2.0.0 optionalDependencies --json
gh workflow run release-smoke.yml --ref "$ref" -f version=2.0.0
```

- Confirm `next` is 2.0.0, `latest` is still the recorded 1.18.x, and all seven
  optional dependencies are pinned to 2.0.0.
- Review all seven smoke jobs. The six Linux and macOS jobs must pass;
  log any Windows failure separately, but don't block on it.
- Try the documented 1.x upgrade and a representative 2.0 workflow on a clean
  install. Check install and runtime reports, support issues, and migration feedback
  for release-blocking regressions. Fix and resoak a replacement if necessary;
  published versions are immutable. Never promote a broken 2.0.0.
- Rerun smoke before promotion. Record the results, the release owner's sign-off,
  and the tested rollback version in the tracking issue.

## Tag the supported 1.x release as `v1`

Do this before moving `latest`, while it still points to the recorded 1.18.x.
Run in Bash and check the version printed before proceeding.

```bash
v1="$(npm view codemod dist-tags.latest)"
printf '1.x / rollback version: %s\n' "$v1"
[[ "$v1" =~ ^1\.18\.[0-9]+$ ]] &&
  npm dist-tag add "codemod@$v1" v1 &&
  test "$(npm view codemod dist-tags.v1)" = "$v1"
```

From the promotion date, ship 1.18.x security fixes for three months. On the 1.x
maintenance branch, carry over the Release CLI workflows and `.github/scripts`
from `main` **before** the first security release, so 1.18.x publishes to `v1`.
The older workflow there may publish to `latest`: don't push a
`codemod-cli@1.18.x` tag by hand.

Also carry over the npm launcher change from `crates/cli/npm/codemod.js` (commit
`3549b04ed`): on 1.x, `shouldBootstrapLatestNoCommand` re-runs a bare `codemod`
(no arguments) as `codemod@latest`, so once 2.0 is on `latest` a bare
`npx codemod@v1` or `npx codemod@1.18.x` starts 2.0. Patched 1.18.x releases
should run their own binary instead (skip the bootstrap for every 1.18.x
release, or bootstrap `codemod@v1`), with a launcher test.

```bash
# Set this to the new, unpublished patch version on the 1.x maintenance branch.
patch='1.18.PATCH'
[[ "$patch" =~ ^1\.18\.[0-9]+$ ]] &&
  gh workflow run cargo-release.yml --ref "$ref" -f version="$patch"
```

After the release, verify `npm view codemod dist-tags` shows the patch under
`v1` and leaves `latest` unchanged. Update the recorded rollback version only
after validating the patch.

## Promote 2.0.0 to `latest`

Once the soak is complete and `v1` is verified, move the wrapper tag. Do not rebuild
or republish. Keep `next` on 2.0.0. Record the promotion date and the end of the
three-month security window.

Later stable releases need no promotion: Release CLI publishes them to
`latest` and marks their GitHub release latest. `promote-cli.sh` moves npm's
`latest` and GitHub's latest release together by hand, for putting them back in
step (see [Script installs](#script-installs)). It refuses prereleases.

```bash
bash .github/scripts/promote-cli.sh 2.0.0
npx --yes --prefer-online codemod@latest --version
```

## Roll back

Set `rollback` to the validated 1.18.x version recorded in the release issue.
Move the wrapper tag back. Do not unpublish or retag the platform packages.

```bash
rollback='1.18.VALIDATED_PATCH'
[[ "$rollback" =~ ^1\.18\.[0-9]+$ ]] &&
  npm dist-tag add "codemod@$rollback" latest &&
  test "$(npm view codemod dist-tags.latest)" = "$rollback" &&
  npx --yes --prefer-online codemod@latest --version
```

Script installs that already updated stay on the newer version: they never
move backwards. Fix forward with a new release and promote it once it has
soaked.

Leave `v1` and `next` as-is, and announce the rollback. It affects future
installs via `latest`; existing installs, locks, and explicit pins do not change.
Do not deprecate 1.x while the rollback is active.

## Deprecate 1.x after the security window

Only run this once 2.x is on `latest` and the three-month security window has
ended. Replace `<YYYY-MM-DD>` with the end-of-support date. Deprecation warns on
install; it does not remove versions or the `v1` tag.

```bash
npm deprecate 'codemod@1.x' 'Codemod 1.x reached end of support on <YYYY-MM-DD> and no longer receives security fixes. Upgrade to Codemod 2.0 or later: npm install -g codemod@latest.'
```

## Script installs

`install.sh` and `install.ps1` (`crates/cli/install/`) install from GitHub
releases into `~/.codemod/bin`, and `codemod self-update` keeps those installs
current. For every release, Release CLI attaches to `codemod-cli@<version>`:

- `codemod-<platform>.gz`: each binary, gzipped, which installs download
- `SHA256SUMS`: checksums of the raw and gzipped binaries
- `manifest.json`: version, minimum version, and the URL and SHA-256 of each
  target's download (`.github/scripts/cli-release-assets.sh`)

An `alpha` release is marked as a prerelease.

Script installs follow the release GitHub marks as latest
(`releases/latest/download/manifest.json`). Release CLI marks a release latest
exactly when it publishes it to npm's `latest`, so the two stay in step, and a
prerelease or maintenance release never becomes latest. If they drift (another
workflow's GitHub release took the latest flag, or after a rollback), put them
back with `bash .github/scripts/promote-cli.sh <version>`.

`promote-cli.sh` refuses a release without `manifest.json`: such a release
predates `codemod self-update`, and script installs of it could never update.
Until the first release with the updater is promoted, GitHub's latest release
has no manifest and the install script fails with a clear error.

The installers are served from codemod.com by the website in `codemod-app`
(`apps/website/public/`), as copies of `crates/cli/install/`. Change them here
first, then copy them there.

`.github/cli-minimum-version` is the oldest version a release still supports.
A script install below it updates in the foreground before its next
interactive command, instead of waiting for the background update. Raise it
only for a fix every install needs, such as a security fix.

`SHA256SUMS` is not signed yet; see the TODO in `cli-release-assets.sh`.

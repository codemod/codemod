# Releasing the Codemod CLI

This is the maintainer procedure for publishing the `codemod` CLI to npm and
GitHub. The root `README.md` and `CONTRIBUTING.md` point here. Agents should
follow this file rather than inventing a release PR title.

The **NPM Release** workflow on every `main` push is Changesets for packages
such as `@jssg/utils`. It does **not** publish `codemod` or the
`@codemod.com/cli-*` platform packages. Those names are ignored in
`.changeset/config.json`.

## Default: fully automatic stable release

Use this path for a normal 2.x patch or minor. Merging the version-bump PR is
what publishes. Do not also dispatch Cargo Release or push the tag by hand.

1. Land the code on `main`. Confirm CI is green and
   `npm view codemod dist-tags.latest` is the version you are replacing.
2. Write the release notes in `CHANGELOG.md` and
   `docs/community/workflows/changelog.mdx`. Land them on `main` first, or
   include them on the bump PR. **Version Bump** only changes `Cargo.toml`
   and `Cargo.lock`. Leave the new version marked unreleased until npm
   publish, then date it with the UTC npm date.
3. Open the bump PR with the **Version Bump** workflow:

```bash
gh workflow run version-bump.yml --ref main -f version=X.Y.Z
```

   That workflow opens a PR titled
   `chore(bump): Bump codemod crates version to vX.Y.Z` against `main`.
   You can also open that PR by hand, as long as the title starts with
   `chore(bump): Bump codemod crates version to v` and the workspace version
   matches. Tag on Version Bump reads the version from that title.
4. Review the bump PR. Wait for CI. Merge it only when you want X.Y.Z on
   npm `latest`. Merging is the publish.
5. **Tag on Version Bump** pushes `codemod-cli@X.Y.Z`. **Cargo Release** then
   builds the seven platform binaries, publishes all eight npm packages, and
   creates the GitHub release. Approve the `production` job if GitHub asks.
   A tag-push run also opens a git-cliff changelog PR; review that alongside
   dating the handwritten 2.x notes.
6. Verify, then smoke-test:

```bash
test "$(npm view codemod dist-tags.latest)" = "X.Y.Z" &&
  test "$(gh api repos/codemod/codemod/releases/latest --jq .tag_name)" = "codemod-cli@X.Y.Z" &&
  gh workflow run release-smoke.yml --ref main -f version=X.Y.Z
```

7. Date the 2.x changelog entries with the UTC npm date if they are still
   unreleased.

Tag on Version Bump looks at the PR title. A PR titled `Release X.Y.Z: …`
merges without tagging, so publishing then needs a Cargo Release dispatch.

## Manual Cargo Release dispatch

Dispatch Cargo Release only when the automatic path cannot run: an alpha, a
release from a branch other than the bump-PR merge on `main`, or recovery
after a failed tag. Use **one** publish path. If the `codemod-cli@<version>`
tag already exists, do not dispatch the same version.

Run these commands from `codemod/codemod` with `gh` authenticated and `npm` signed in
as a maintainer authorized to change `codemod` dist-tags. Set `ref` to the pushed
release branch containing these workflows and the exact code you intend to ship.
GitHub requires each manually dispatched workflow to exist on the default branch.
Check the resolved commit before shipment and approve the `production` job if prompted.

```bash
ref='RELEASE_BRANCH'
```

The Cargo Release workflow publishes the seven platform packages **before** the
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
version it points to. Any other version, or a dispatch whose `dist-tag` is not
the route's, fails before anything is built or published. A tag push (`codemod-cli@<version>`, which Tag on
Version Bump creates from a merged bump PR) routes the same way. Check a version's
route locally with
`NPM_LATEST="$(npm view codemod dist-tags.latest)" bash .github/scripts/release-route.sh tag codemod-cli@<version>`.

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
gh workflow run cargo-release.yml --ref "$ref" -f version="$version" -f dist-tag=alpha
```

After Cargo Release succeeds, verify `alpha` points to that version and smoke-test it:

```bash
test "$(npm view codemod dist-tags.alpha)" = "$version" &&
  gh workflow run release-smoke.yml --ref "$ref" -f version="$version"
```

## Publish a stable release

Prefer [Default: fully automatic stable release](#default-fully-automatic-stable-release).
A stable 2.x release publishes straight to npm's `latest` and becomes GitHub's
latest release.

To dispatch instead of merging a bump PR:

```bash
version=2.1.1
gh workflow run cargo-release.yml --ref "$ref" -f version="$version" -f dist-tag=latest
```

Cargo Release rewrites the workspace version to the dispatched value at build
time, so `codemod --version` matches npm. Still land the same bump on `main`
afterwards so the repo and the published CLI stay in step.

Afterwards, check that `npm view codemod dist-tags.latest` and
`gh api repos/codemod/codemod/releases/latest --jq .tag_name` both show it, and
smoke-test it with `release-smoke.yml` as for an alpha.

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
gh workflow run cargo-release.yml --ref "$ref" -f version="$version" -f dist-tag=next
```

Use only one publishing path. Pushing `codemod-cli@2.0.0` also runs Cargo Release,
routed to `next`, plus the existing GitHub Release jobs. Don't push that tag after
publishing the same version by dispatch; npm won't let the workflow publish it again.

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
maintenance branch, carry over the Cargo Release routing (`release-route.sh` and
the `release_metadata` job) that sends stable `codemod-cli@1.18.x` tags to `v1`
**before** pushing a security release tag. A workflow at an older tag commit may
still publish to `latest`.

Also carry over the npm launcher change from `crates/cli/npm/codemod.js` (commit
`3549b04ed`): on 1.x, `shouldBootstrapLatestNoCommand` re-runs a bare `codemod`
(no arguments) as `codemod@latest`, so once 2.0 is on `latest` a bare
`npx codemod@v1` or `npx codemod@1.18.x` starts 2.0. Patched 1.18.x releases
should run their own binary instead (skip the bootstrap for every 1.18.x
release, or bootstrap `codemod@v1`), with a launcher test.

```bash
# Set this to the new, unpublished patch version on the 1.x maintenance branch.
patch='1.18.PATCH'
tag="codemod-cli@$patch"
[[ "$patch" =~ ^1\.18\.[0-9]+$ ]] &&
  git tag "$tag" &&
  git push origin "refs/tags/$tag"
```

After the release, verify `npm view codemod dist-tags` shows the patch under
`v1` and leaves `latest` unchanged. Update the recorded rollback version only
after validating the patch.

## Promote 2.0.0 to `latest`

Once the soak is complete and `v1` is verified, move the wrapper tag. Do not rebuild
or republish. Keep `next` on 2.0.0. Record the promotion date and the end of the
three-month security window.

Later stable releases need no promotion: Cargo Release publishes them to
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
current. For every release, Cargo Release attaches to `codemod-cli@<version>`:

- `codemod-<platform>.gz`: each binary, gzipped, which installs download
- `SHA256SUMS`: checksums of the raw and gzipped binaries
- `manifest.json`: version, minimum version, and the URL and SHA-256 of each
  target's download (`.github/scripts/cli-release-assets.sh`)

A dispatch creates the release too (a prerelease for `alpha`), with a
`codemod-cli@<version>` tag on the dispatched commit.

Script installs follow the release GitHub marks as latest
(`releases/latest/download/manifest.json`). Cargo Release marks a release latest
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

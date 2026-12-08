#!/bin/sh
# Installs the codemod CLI into ~/.codemod/bin, where `codemod self-update`
# and the daily background update can replace it without sudo.
#
#   curl -fsSL https://codemod.com/install.sh | sh
#   curl -fsSL https://codemod.com/install.sh | sh -s -- --channel next
#   curl -fsSL https://codemod.com/install.sh | sh -s -- --version 2.1.0
#
# Environment:
#   CODEMOD_HOME            install root (default ~/.codemod)
#   CODEMOD_NO_MODIFY_PATH  set to 1 to leave shell startup files alone
#   CODEMOD_RELEASES_URL    replaces https://github.com/codemod/codemod/releases/download
#                           (for testing against a local server)
#
# Everything is inside main(), which runs on the last line, so a download cut
# short by the network runs nothing.

set -eu

GITHUB_RELEASES="https://github.com/codemod/codemod/releases/download"
# The gnu builds come from Ubuntu 22.04. Older glibc gets the static musl build.
MIN_GLIBC_MAJOR=2
MIN_GLIBC_MINOR=35

say() {
  printf 'codemod: %s\n' "$*" >&2
}

fail() {
  say "error: $*"
  exit 1
}

usage() {
  cat <<'EOF'
Install the codemod CLI.

Usage: install.sh [--channel stable|next|alpha] [--version VERSION] [--no-modify-path]

  --channel CHANNEL   release channel to install and follow (default: stable)
  --version VERSION   install this exact version; automatic updates stay off
                      until you run `codemod self-update`
  --no-modify-path    do not add ~/.codemod/bin to PATH in shell startup files
EOF
}

has() {
  command -v "$1" > /dev/null 2>&1
}

download() {
  if has curl; then
    if [ -n "${CODEMOD_RELEASES_URL:-}" ]; then
      curl -fsSL --retry 3 -o "$2" "$1"
    else
      curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$2" "$1"
    fi
  elif has wget; then
    wget -q -O "$2" "$1"
  else
    fail "curl or wget is required"
  fi
}

sha256_of() {
  if has sha256sum; then
    sha256sum "$1" | cut -d' ' -f1
  elif has shasum; then
    shasum -a 256 "$1" | cut -d' ' -f1
  elif has openssl; then
    openssl dgst -sha256 -r "$1" | cut -d' ' -f1
  else
    fail "sha256sum, shasum or openssl is required to verify the download"
  fi
}

is_musl() {
  for loader in /lib/ld-musl-*.so.1; do
    [ -e "$loader" ] && return 0
  done
  ldd --version 2>&1 | grep -qi musl
}

glibc_is_recent() {
  # "glibc 2.35"
  version=$(getconf GNU_LIBC_VERSION 2> /dev/null | sed -n 's/^glibc \([0-9]*\)\.\([0-9]*\).*/\1 \2/p')
  [ -n "$version" ] || return 1
  major=${version% *}
  minor=${version#* }
  [ "$major" -gt "$MIN_GLIBC_MAJOR" ] ||
    { [ "$major" -eq "$MIN_GLIBC_MAJOR" ] && [ "$minor" -ge "$MIN_GLIBC_MINOR" ]; }
}

detect_target() {
  os=$(uname -s)
  arch=$(uname -m)
  case "$arch" in
    x86_64 | amd64) arch=x86_64 ;;
    arm64 | aarch64) arch=aarch64 ;;
    *) fail "no codemod build for $arch processors" ;;
  esac
  case "$os" in
    Darwin)
      # An x86_64 shell under Rosetta on Apple silicon: install the native build.
      if [ "$arch" = x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2> /dev/null || true)" = 1 ]; then
        arch=aarch64
      fi
      echo "$arch-apple-darwin"
      ;;
    Linux)
      if is_musl || ! glibc_is_recent; then
        echo "$arch-unknown-linux-musl"
      else
        echo "$arch-unknown-linux-gnu"
      fi
      ;;
    MINGW* | MSYS* | CYGWIN* | Windows_NT)
      fail "on Windows, install from PowerShell: irm https://codemod.com/install.ps1 | iex"
      ;;
    *) fail "no codemod build for $os" ;;
  esac
}

# Prints the value of "key": "value" in a flattened JSON object.
json_string() {
  printf '%s' "$2" | sed -n "s/.*\"$1\"[[:space:]]*:[[:space:]]*\"\([^\"]*\)\".*/\1/p"
}

# Prints the body of "target": {...} in the flattened manifest.
manifest_target() {
  printf '%s' "$2" | sed -n "s/.*\"$1\"[[:space:]]*:[[:space:]]*{\([^}]*\)}.*/\1/p"
}

# The line that puts the bin directory on PATH, written with $HOME when the
# install is in the default place so the startup file stays portable.
path_entry() {
  if [ "$1" = "$HOME/.codemod/bin" ]; then
    # shellcheck disable=SC2016
    echo '$HOME/.codemod/bin'
  else
    echo "$1"
  fi
}

add_line_once() {
  file=$1
  marker=$2
  line=$3
  if [ -f "$file" ] && grep -F "$marker" "$file" > /dev/null 2>&1; then
    return 0
  fi
  mkdir -p "$(dirname "$file")"
  printf '\n# Added by the codemod installer\n%s\n' "$line" >> "$file"
  say "added $marker to PATH in $file"
}

modify_path() {
  bin_dir=$1
  entry=$(path_entry "$bin_dir")
  posix_line="export PATH=\"$entry:\$PATH\""
  case "$(basename "${SHELL:-sh}")" in
    zsh) add_line_once "${ZDOTDIR:-$HOME}/.zshrc" "$entry" "$posix_line" ;;
    bash)
      add_line_once "$HOME/.bashrc" "$entry" "$posix_line"
      # macOS terminals start login shells, which read .bash_profile.
      if [ "$(uname -s)" = Darwin ] || [ -f "$HOME/.bash_profile" ]; then
        add_line_once "$HOME/.bash_profile" "$entry" "$posix_line"
      fi
      ;;
    fish)
      add_line_once "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/codemod.fish" "$entry" \
        "contains \"$entry\" \$PATH; or set -gx PATH \"$entry\" \$PATH"
      ;;
    *) add_line_once "$HOME/.profile" "$entry" "$posix_line" ;;
  esac
}

main() {
  channel=stable
  version=
  modify_path=1
  [ "${CODEMOD_NO_MODIFY_PATH:-}" = 1 ] && modify_path=0

  while [ $# -gt 0 ]; do
    case "$1" in
      --channel)
        [ $# -ge 2 ] || fail "--channel needs a value"
        channel=$2
        shift 2
        ;;
      --channel=*)
        channel=${1#--channel=}
        shift
        ;;
      --version)
        [ $# -ge 2 ] || fail "--version needs a value"
        version=${2#v}
        shift 2
        ;;
      --version=*)
        version=${1#--version=}
        version=${version#v}
        shift
        ;;
      --no-modify-path)
        modify_path=0
        shift
        ;;
      -h | --help)
        usage
        exit 0
        ;;
      *) fail "unknown option $1 (see --help)" ;;
    esac
  done

  case "$channel" in
    stable | next | alpha) ;;
    *) fail "unknown channel $channel: use stable, next or alpha" ;;
  esac
  case "$version" in
    "" | [0-9]*.[0-9]*.[0-9]*) ;;
    *) fail "not a version: $version" ;;
  esac
  [ -n "${HOME:-}" ] || fail "HOME is not set"

  releases=${CODEMOD_RELEASES_URL:-$GITHUB_RELEASES}
  releases=${releases%/}
  if [ -n "$version" ]; then
    manifest_url="$releases/codemod-cli%40$version/manifest.json"
    auto_update=false
  else
    manifest_url="$releases/codemod-cli-channels/$channel.json"
    auto_update=true
  fi

  target=$(detect_target)
  codemod_home=${CODEMOD_HOME:-$HOME/.codemod}
  bin_dir="$codemod_home/bin"

  tmp=$(mktemp -d 2> /dev/null || mktemp -d -t codemod-install)
  trap 'rm -rf "$tmp"' EXIT
  trap 'exit 1' INT TERM

  download "$manifest_url" "$tmp/manifest.json" ||
    fail "could not download $manifest_url"
  manifest=$(tr -d '\n\r\t' < "$tmp/manifest.json")
  release_version=$(json_string version "$manifest")
  [ -n "$release_version" ] || fail "$manifest_url is not a codemod release manifest"
  entry=$(manifest_target "$target" "$manifest")
  [ -n "$entry" ] || fail "codemod $release_version has no build for $target"
  url=$(json_string url "$entry")
  expected_sha=$(json_string sha256 "$entry")
  [ -n "$url" ] && [ -n "$expected_sha" ] || fail "the manifest entry for $target is incomplete"

  say "installing codemod $release_version ($target)"
  download "$url" "$tmp/download" || fail "could not download $url"
  actual_sha=$(sha256_of "$tmp/download")
  [ "$actual_sha" = "$expected_sha" ] ||
    fail "checksum mismatch for $url: expected $expected_sha, got $actual_sha"
  case "$url" in
    *.gz) gzip -dc "$tmp/download" > "$tmp/codemod" || fail "could not unpack $url" ;;
    *) mv "$tmp/download" "$tmp/codemod" ;;
  esac
  chmod 755 "$tmp/codemod"

  reported=$(CODEMOD_NO_AUTO_UPDATE=1 "$tmp/codemod" --version 2>&1) ||
    fail "the downloaded codemod does not run on this machine: $reported"
  case "$reported" in
    *"$release_version"*) ;;
    *) fail "the downloaded binary reports \"$reported\", not $release_version" ;;
  esac

  mkdir -p "$bin_dir"
  # Copy next to the destination, then rename: replacing is one atomic step.
  cp "$tmp/codemod" "$bin_dir/.codemod-install.$$"
  if [ -f "$bin_dir/codemod" ]; then
    cp -p "$bin_dir/codemod" "$bin_dir/codemod.old"
  fi
  mv -f "$bin_dir/.codemod-install.$$" "$bin_dir/codemod"

  installed_at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  cat > "$codemod_home/install.json.$$" <<EOF
{
  "method": "script",
  "channel": "$channel",
  "auto_update": $auto_update,
  "version": "$release_version",
  "target": "$target",
  "installed_at": "$installed_at"
}
EOF
  mv -f "$codemod_home/install.json.$$" "$codemod_home/install.json"

  say "installed $bin_dir/codemod"
  if [ "$modify_path" = 1 ]; then
    modify_path "$bin_dir"
  fi

  case ":$PATH:" in
    *":$bin_dir:"*)
      found=$(command -v codemod 2> /dev/null || true)
      if [ -n "$found" ] && [ "$found" != "$bin_dir/codemod" ]; then
        say "warning: $found comes before $bin_dir/codemod on PATH"
      fi
      ;;
    *)
      say "to use it in this shell, run: export PATH=\"$bin_dir:\$PATH\""
      ;;
  esac
  if [ "$auto_update" = true ]; then
    say "codemod updates itself on the $channel channel (set CODEMOD_NO_AUTO_UPDATE=1 to stop)"
  else
    say "automatic updates are off for this pinned version; run \`codemod self-update\` to resume them"
  fi
}

main "$@"

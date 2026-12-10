#!/usr/bin/env node

const { spawn } = require("node:child_process");
const fs = require("fs");
const path = require("path");

const binaryName = process.platform === "win32" ? "codemod.exe" : "codemod";
const CODEMOD_BOOTSTRAPPED_ENV = "CODEMOD_BOOTSTRAPPED";
/** Workspace / unpublished package.json version — not a real release. */
const UNPUBLISHED_CHECKOUT_VERSION = "0.0.0";

function detectPackageName({ platform = process.platform, arch = process.arch, libcFamily } = {}) {
  switch (platform) {
    case "darwin":
      if (arch === "arm64") {
        return "@codemod.com/cli-darwin-arm64";
      }
      if (arch === "x64") {
        return "@codemod.com/cli-darwin-x64";
      }
      break;
    case "linux": {
      const { familySync, MUSL } = require("detect-libc");
      const detectedLibcFamily = libcFamily ?? familySync();
      const libcSuffix =
        detectedLibcFamily === MUSL ? "musl" : arch === "arm" ? "gnueabihf" : "gnu";
      if (arch === "x64") {
        return `@codemod.com/cli-linux-x64-${libcSuffix}`;
      }
      if (arch === "arm64") {
        return `@codemod.com/cli-linux-arm64-${libcSuffix}`;
      }
      break;
    }
    case "win32":
      if (arch === "x64") {
        return "@codemod.com/cli-win32-x64-msvc";
      }
      if (arch === "arm64") {
        return "@codemod.com/cli-win32-arm64-msvc";
      }
      break;
    default:
      break;
  }

  return null;
}

function failToLocateBinary(pkgName, originalError) {
  const messages = ["Failed to locate the codemod native binary."];

  if (pkgName) {
    messages.push(`Expected package: ${pkgName}`);
  } else {
    messages.push("This platform does not have a published prebuilt codemod binary.");
  }

  if (originalError) {
    messages.push(`Underlying error: ${originalError.message}`);
  }

  messages.push(
    "If you are installing from npm, ensure optional dependencies are enabled (e.g. do not use --no-optional).",
  );
  messages.push(
    "For local development, run `cargo build --release --package codemod` before invoking this script.",
  );

  console.error(messages.join("\n"));
  process.exit(1);
}

/** Where the native binary is; `binaryPath` is null when it cannot be found. */
function findBinaryPath() {
  const pkgName = detectPackageName();
  let moduleError = null;

  if (pkgName) {
    try {
      const pkgDir = path.dirname(
        require.resolve(`${pkgName}/package.json`, { paths: [__dirname] }),
      );
      const candidate = path.join(pkgDir, binaryName);
      if (fs.existsSync(candidate)) {
        return { binaryPath: candidate, pkgName };
      }
    } catch (err) {
      moduleError = err;
    }
  }

  // A checkout of the codemod repository: a local cargo build.
  for (const profile of ["release", "debug"]) {
    const candidate = path.join(__dirname, "..", "..", "..", "target", profile, binaryName);
    if (fs.existsSync(candidate)) {
      return { binaryPath: candidate, pkgName: null };
    }
  }

  return { binaryPath: null, pkgName, error: moduleError };
}

function resolveBinaryPath() {
  const found = findBinaryPath();
  if (found.binaryPath) {
    return found;
  }
  failToLocateBinary(found.pkgName, found.error);
}

function npmExecutable(platform = process.platform) {
  return platform === "win32" ? "npm.cmd" : "npm";
}

function latestBootstrapArgs(argv = []) {
  return [
    "exec",
    "--yes",
    "--prefer-online",
    "--package",
    "codemod@latest",
    "--",
    "codemod",
    ...argv,
  ];
}

/** This package's version: `0.0.0` in a checkout, set when it is published. */
function ownVersion() {
  try {
    return require("./package.json").version;
  } catch {
    return UNPUBLISHED_CHECKOUT_VERSION;
  }
}

function isUnpublishedCheckout(version = ownVersion()) {
  return version === UNPUBLISHED_CHECKOUT_VERSION;
}

/**
 * Whether a bare `codemod` re-runs as `codemod@latest`, the newest release.
 * A prerelease (`2.0.0-alpha.7`) and any 2.x or newer release run themselves:
 * `latest` may be another release line (1.x while 2.0 is on `next`), which
 * would not run their packages.
 */
function shouldBootstrapLatestNoCommand(argv, env = process.env, version = ownVersion()) {
  if (argv.length !== 0 || env[CODEMOD_BOOTSTRAPPED_ENV] || version.includes("-")) {
    return false;
  }
  const major = Number.parseInt(version.split(".")[0], 10);
  return !(Number.isFinite(major) && major >= 2);
}

/**
 * Unpublished checkouts (version `0.0.0`) have empty platform stubs and often
 * no cargo build. Prefer the published CLI over a hard failure so `npx
 * codemod …` from this repo behaves like anywhere else.
 */
function shouldBootstrapLatestWhenBinaryMissing(env = process.env, version = ownVersion()) {
  if (env[CODEMOD_BOOTSTRAPPED_ENV]) {
    return false;
  }
  return isUnpublishedCheckout(version);
}

function spawnLatestCli({
  argv = [],
  env = process.env,
  platform = process.platform,
  spawnImpl = spawn,
} = {}) {
  return spawnImpl(npmExecutable(platform), latestBootstrapArgs(argv), {
    stdio: "inherit",
    env: {
      ...env,
      [CODEMOD_BOOTSTRAPPED_ENV]: "1",
    },
  });
}

function spawnResolvedBinary({
  argv,
  spawnImpl = spawn,
  resolveBinaryPathImpl = resolveBinaryPath,
}) {
  const { binaryPath } = resolveBinaryPathImpl();
  return spawnImpl(binaryPath, argv, {
    stdio: "inherit",
  });
}

function run({
  argv = process.argv.slice(2),
  env = process.env,
  platform = process.platform,
  spawnImpl = spawn,
  findBinaryPathImpl = findBinaryPath,
  version = ownVersion(),
} = {}) {
  if (shouldBootstrapLatestNoCommand(argv, env, version)) {
    return spawnLatestCli({ argv, env, platform, spawnImpl });
  }

  const found = findBinaryPathImpl();
  if (found.binaryPath) {
    return spawnImpl(found.binaryPath, argv, {
      stdio: "inherit",
    });
  }

  if (shouldBootstrapLatestWhenBinaryMissing(env, version)) {
    return spawnLatestCli({ argv, env, platform, spawnImpl });
  }

  failToLocateBinary(found.pkgName, found.error);
}

function attachChildLifecycle(
  child,
  { signalSource = process, processObject = process, logger = console.error } = {},
) {
  child.on("error", (error) => {
    logger("Failed to execute codemod binary.");
    logger(error);
    processObject.exit(1);
  });

  const signals = ["SIGINT", "SIGTERM", "SIGHUP"];

  const forwarders = signals.map((signal) => {
    const handler = () => {
      if (child.killed) {
        return;
      }
      try {
        child.kill(signal);
      } catch (_) {
        // Ignore
      }
    };
    signalSource.on(signal, handler);
    return { signal, handler };
  });

  child.on("exit", (code, signal) => {
    forwarders.forEach(({ signal, handler }) => {
      signalSource.removeListener(signal, handler);
    });

    if (signal) {
      processObject.kill(processObject.pid, signal);
    } else {
      processObject.exit(code == null ? 1 : code);
    }
  });
}

function main() {
  const child = run();
  attachChildLifecycle(child);
}

if (require.main === module) {
  main();
}

module.exports = {
  CODEMOD_BOOTSTRAPPED_ENV,
  UNPUBLISHED_CHECKOUT_VERSION,
  detectPackageName,
  findBinaryPath,
  latestBootstrapArgs,
  npmExecutable,
  isUnpublishedCheckout,
  shouldBootstrapLatestNoCommand,
  shouldBootstrapLatestWhenBinaryMissing,
  spawnLatestCli,
  spawnResolvedBinary,
  run,
  attachChildLifecycle,
};

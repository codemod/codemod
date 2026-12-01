#!/usr/bin/env node

const { spawn } = require("node:child_process");
const fs = require("fs");
const path = require("path");

const binaryName = process.platform === "win32" ? "codemod.exe" : "codemod";
const CODEMOD_BOOTSTRAPPED_ENV = "CODEMOD_BOOTSTRAPPED";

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
    "For local development, run `cargo build --package codemod-cli --release` before invoking this script.",
  );

  console.error(messages.join("\n"));
  process.exit(1);
}

function resolveBinaryPath() {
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
      if (err.code !== "MODULE_NOT_FOUND") {
        moduleError = err;
      } else {
        moduleError = err;
      }
    }
  }

  const releaseCandidate = path.join(__dirname, "..", "..", "..", "target", "release", binaryName);
  if (fs.existsSync(releaseCandidate)) {
    return { binaryPath: releaseCandidate, pkgName: null };
  }

  const debugCandidate = path.join(__dirname, "..", "..", "..", "target", "debug", binaryName);

  if (fs.existsSync(debugCandidate)) {
    return { binaryPath: debugCandidate, pkgName: null };
  }

  failToLocateBinary(pkgName, moduleError);
}

function npmExecutable(platform = process.platform) {
  return platform === "win32" ? "npm.cmd" : "npm";
}

function latestBootstrapArgs() {
  return ["exec", "--yes", "--prefer-online", "--package", "codemod@latest", "--", "codemod"];
}

function shouldBootstrapLatestNoCommand(argv, env = process.env) {
  return argv.length === 0 && !env[CODEMOD_BOOTSTRAPPED_ENV];
}

function spawnLatestCli({ env = process.env, platform = process.platform, spawnImpl = spawn }) {
  return spawnImpl(npmExecutable(platform), latestBootstrapArgs(), {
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
  resolveBinaryPathImpl = resolveBinaryPath,
} = {}) {
  if (shouldBootstrapLatestNoCommand(argv, env)) {
    return spawnLatestCli({ env, platform, spawnImpl });
  }

  return spawnResolvedBinary({ argv, spawnImpl, resolveBinaryPathImpl });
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
  detectPackageName,
  latestBootstrapArgs,
  npmExecutable,
  shouldBootstrapLatestNoCommand,
  spawnLatestCli,
  spawnResolvedBinary,
  run,
  attachChildLifecycle,
};

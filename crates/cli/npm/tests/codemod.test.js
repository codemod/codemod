const test = require("node:test");
const assert = require("node:assert/strict");
const { EventEmitter } = require("node:events");

const {
  CODEMOD_BOOTSTRAPPED_ENV,
  detectPackageName,
  latestBootstrapArgs,
  npmExecutable,
  shouldBootstrapLatestNoCommand,
  shouldBootstrapLatestWhenBinaryMissing,
  run,
} = require("../codemod.js");

test("detectPackageName selects the Linux package for the current libc", () => {
  assert.equal(
    detectPackageName({ platform: "linux", arch: "x64", libcFamily: "glibc" }),
    "@codemod.com/cli-linux-x64-gnu",
  );
  assert.equal(
    detectPackageName({ platform: "linux", arch: "x64", libcFamily: "musl" }),
    "@codemod.com/cli-linux-x64-musl",
  );
  assert.equal(
    detectPackageName({ platform: "linux", arch: "arm64", libcFamily: "musl" }),
    "@codemod.com/cli-linux-arm64-musl",
  );
});

test("shouldBootstrapLatestNoCommand only bootstraps bare invocation", () => {
  assert.equal(shouldBootstrapLatestNoCommand([], {}), true);
  assert.equal(shouldBootstrapLatestNoCommand(["--help"], {}), false);
  assert.equal(shouldBootstrapLatestNoCommand(["init"], {}), false);
  assert.equal(shouldBootstrapLatestNoCommand([], { [CODEMOD_BOOTSTRAPPED_ENV]: "1" }), false);
});

test("a prerelease never bootstraps codemod@latest, another release line", () => {
  assert.equal(shouldBootstrapLatestNoCommand([], {}, "2.0.0-alpha.7"), false);
  assert.equal(shouldBootstrapLatestNoCommand([], {}, "1.18.7"), true);
});

test("a stable 2.x release never bootstraps codemod@latest", () => {
  // While 2.0 is on `next`, `latest` is 1.x: a bare 2.0.0 must run itself.
  assert.equal(shouldBootstrapLatestNoCommand([], {}, "2.0.0"), false);
  assert.equal(shouldBootstrapLatestNoCommand([], {}, "2.3.1"), false);
  assert.equal(shouldBootstrapLatestNoCommand([], {}, "10.0.0"), false);
});

test("unpublished checkouts bootstrap when the native binary is missing", () => {
  assert.equal(shouldBootstrapLatestWhenBinaryMissing({}, "0.0.0"), true);
  assert.equal(
    shouldBootstrapLatestWhenBinaryMissing({ [CODEMOD_BOOTSTRAPPED_ENV]: "1" }, "0.0.0"),
    false,
  );
  assert.equal(shouldBootstrapLatestWhenBinaryMissing({}, "2.1.2"), false);
  assert.equal(shouldBootstrapLatestWhenBinaryMissing({}, "1.18.7"), false);
});

test("run with no arguments on 2.0.0 runs its own installed binary", () => {
  const calls = [];
  const fakeChild = new EventEmitter();

  run({
    argv: [],
    env: { PATH: process.env.PATH || "" },
    platform: "linux",
    version: "2.0.0",
    spawnImpl(command, args, options) {
      calls.push({ command, args, options });
      return fakeChild;
    },
    findBinaryPathImpl() {
      return { binaryPath: "/tmp/codemod" };
    },
  });

  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "/tmp/codemod");
  assert.deepEqual(calls[0].args, []);
  assert.deepEqual(calls[0].options, { stdio: "inherit" });
});

test("latest bootstrap args target codemod@latest with prefer-online", () => {
  assert.deepEqual(latestBootstrapArgs(), [
    "exec",
    "--yes",
    "--prefer-online",
    "--package",
    "codemod@latest",
    "--",
    "codemod",
  ]);
  assert.deepEqual(latestBootstrapArgs(["--version"]), [
    "exec",
    "--yes",
    "--prefer-online",
    "--package",
    "codemod@latest",
    "--",
    "codemod",
    "--version",
  ]);
});

test("npmExecutable uses npm.cmd on Windows", () => {
  assert.equal(npmExecutable("win32"), "npm.cmd");
  assert.equal(npmExecutable("linux"), "npm");
});

test("run bootstraps bare no-command invocation through npm exec", () => {
  const calls = [];
  const fakeChild = new EventEmitter();

  run({
    argv: [],
    env: { PATH: process.env.PATH || "" },
    platform: "linux",
    version: "1.18.7",
    spawnImpl(command, args, options) {
      calls.push({ command, args, options });
      return fakeChild;
    },
    findBinaryPathImpl() {
      throw new Error("should not resolve local binary during bootstrap");
    },
  });

  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "npm");
  assert.deepEqual(calls[0].args, latestBootstrapArgs());
  assert.equal(calls[0].options.stdio, "inherit");
  assert.equal(calls[0].options.env[CODEMOD_BOOTSTRAPPED_ENV], "1");
});

test("run resolves the native binary for explicit commands", () => {
  const calls = [];
  const fakeChild = new EventEmitter();

  run({
    argv: ["init"],
    spawnImpl(command, args, options) {
      calls.push({ command, args, options });
      return fakeChild;
    },
    findBinaryPathImpl() {
      return { binaryPath: "/tmp/codemod" };
    },
  });

  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "/tmp/codemod");
  assert.deepEqual(calls[0].args, ["init"]);
  assert.deepEqual(calls[0].options, { stdio: "inherit" });
});

test("run bootstraps codemod@latest from an unpublished checkout without a binary", () => {
  const calls = [];
  const logs = [];
  const fakeChild = new EventEmitter();

  run({
    argv: ["--version"],
    env: { PATH: process.env.PATH || "" },
    platform: "linux",
    version: "0.0.0",
    spawnImpl(command, args, options) {
      calls.push({ command, args, options });
      return fakeChild;
    },
    findBinaryPathImpl() {
      return { binaryPath: null, pkgName: "@codemod.com/cli-linux-x64-gnu" };
    },
    logger(message) {
      logs.push(message);
    },
  });

  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "npm");
  assert.deepEqual(calls[0].args, latestBootstrapArgs(["--version"]));
  assert.equal(calls[0].options.env[CODEMOD_BOOTSTRAPPED_ENV], "1");
  assert.match(logs.join("\n"), /running codemod@latest/);
});

test("run keeps a local cargo binary in an unpublished checkout", () => {
  const calls = [];
  const fakeChild = new EventEmitter();

  run({
    argv: ["init"],
    env: { PATH: process.env.PATH || "" },
    platform: "linux",
    version: "0.0.0",
    spawnImpl(command, args, options) {
      calls.push({ command, args, options });
      return fakeChild;
    },
    findBinaryPathImpl() {
      return { binaryPath: "/repo/target/release/codemod", pkgName: null };
    },
  });

  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, "/repo/target/release/codemod");
  assert.deepEqual(calls[0].args, ["init"]);
});

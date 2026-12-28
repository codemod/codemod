import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { ConsoleStdout, OpenFile, WASI, File as WasiFile } from "@bjorn3/browser_wasi_shim";
import { Playground } from "./playground.js";
import type { ModuleSpec, Sandbox } from "./types.js";
import type { UUID } from "./types.js";

export { NodeSandbox };

async function loadWasmRuntime(): Promise<Buffer> {
  const wasmFile = import.meta.resolve("@codemod.com/codemod-sandbox/sandbox.wasm");
  return readFile(fileURLToPath(wasmFile));
}

export interface LogEntry {
  timestamp: number;
  level: "info" | "warn" | "error";
  message: string;
}

class NodeSandbox implements Sandbox {
  private readonly runtime: Promise<BufferSource | WebAssembly.Module>;
  private sandbox: Playground | null = null;
  private logs: LogEntry[] = [];

  constructor(runtime?: BufferSource | WebAssembly.Module) {
    this.runtime = runtime ? Promise.resolve(runtime) : loadWasmRuntime();
  }

  async initializeTreeSitter(locateFile: (path: string) => string) {
    const instance = await this.getWasmInstance();
    await instance.initializeTreeSitter({ locateFile });
  }

  async setupParser(lang: string, path: string) {
    const instance = await this.getWasmInstance();
    return instance.setupParser(lang, path);
  }

  getLogs() {
    return this.logs;
  }

  clearLogs() {
    this.logs = [];
  }

  private async getWasmInstance() {
    if (this.sandbox) {
      return this.sandbox;
    }

    const runtime = await this.runtime;

    const wasiInstance = new WASI(
      [],
      [],
      [
        new OpenFile(new WasiFile([])), // stdin
        ConsoleStdout.lineBuffered((message) =>
          this.logs.push({
            timestamp: Date.now(),
            level: "info",
            message,
          }),
        ),
        ConsoleStdout.lineBuffered((message) =>
          this.logs.push({
            timestamp: Date.now(),
            level: "warn",
            message,
          }),
        ),
      ],
    );

    const sandbox = new Playground();
    const module =
      runtime instanceof WebAssembly.Module ? runtime : await WebAssembly.compile(runtime);
    const instance = await WebAssembly.instantiate(module, {
      ...sandbox.imports,
      wasi_snapshot_preview1: wasiInstance.wasiImport,
    });
    // Not `start()`: the module has no `_start`.
    wasiInstance.initialize(instance as never);
    sandbox.start(instance);
    this.sandbox = sandbox;

    return this.sandbox;
  }

  async getWasmExports() {
    const instance = await this.getWasmInstance();

    return {
      scanFind: instance.scanFind,
      scanFix: instance.scanFix,
      dumpASTNodes: instance.dumpASTNodes,
      dumpPattern: instance.dumpPattern,
    };
  }

  async runModule(
    sessionId: UUID,
    operation: "default" | "describe",
    moduleRegistry: ModuleSpec,
    moduleName: string,
    moduleInputs: Record<string, unknown>,
  ) {
    const moduleCode = moduleRegistry[moduleName];

    if (!moduleCode) {
      return { $error: `Unable to find module "${moduleName}"` };
    }

    this.clearLogs();

    const instance = await this.getWasmInstance();

    const executionResult = await instance.runModule(
      sessionId,
      operation,
      moduleName,
      moduleRegistry,
      moduleCode,
      JSON.stringify(moduleInputs),
    );

    return executionResult;
  }
}

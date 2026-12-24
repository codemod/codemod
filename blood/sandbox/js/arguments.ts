// Arguments of functions that code calls, checked as the ones that Rust
// defined were: with the same `TypeError`s.

/** What the engine calls the type of a value. */
export function typeName(value: unknown): string {
  if (value === null) return "null";
  if (Array.isArray(value)) return "array";
  switch (typeof value) {
    case "boolean":
      return "bool";
    case "number":
      return (value | 0) === value && !Object.is(value, -0) ? "int" : "float";
    case "bigint":
      return "BigInt";
    case "function":
      return isConstructor(value) ? "constructor" : "function";
    case "object":
      if (value instanceof Promise) return "promise";
      return value instanceof Error ? "exception" : "object";
    default:
      return typeof value;
  }
}

function isConstructor(value: Function): boolean {
  try {
    Reflect.construct(Object, [], value);
    return true;
  } catch {
    return false;
  }
}

function wrong(value: unknown, type: string): TypeError {
  return new TypeError(`Error converting from js '${typeName(value)}' into type '${type}'`);
}

export function text(value: unknown): string {
  if (typeof value !== "string") throw wrong(value, "string");
  return value;
}

/** Text, or null for undefined and null. */
export function maybeText(value: unknown): string | null {
  return value === undefined || value === null ? null : text(value);
}

export function maybeFlag(value: unknown): boolean | null {
  if (value === undefined || value === null) return null;
  if (typeof value !== "boolean") throw wrong(value, "bool");
  return value;
}

export function callable(value: unknown): (...args: unknown[]) => unknown {
  if (typeof value !== "function") throw wrong(value, "function");
  return value as (...args: unknown[]) => unknown;
}

/** An error as the engine writes one that ends an isolate. */
export function described(error: unknown): string {
  return error instanceof Error ? `Error: ${error.message}\n${error.stack ?? ""}` : String(error);
}

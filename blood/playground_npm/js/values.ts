// Values that code gives the page, as `crates/engines/web/src/js/value.rs`
// writes them.

const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

export function readValues(bytes: Uint8Array<ArrayBuffer>): unknown {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let at = 0;

  const length = (): number => {
    at += 4;
    return view.getUint32(at - 4, true);
  };
  const text = (): string => {
    const size = length();
    at += size;
    return decoder.decode(bytes.subarray(at - size, at));
  };
  const value = (): unknown => {
    at += 1;
    switch (bytes[at - 1]) {
      case 1:
        return null;
      case 2:
        return false;
      case 3:
        return true;
      case 4:
        at += 8;
        return view.getFloat64(at - 8, true);
      case 5:
        return text();
      case 6:
        return Array.from({ length: length() }, value);
      case 7: {
        const object = {};
        for (let left = length(); left > 0; left -= 1) {
          // Not set: `__proto__` is a key like any other.
          const key = text();
          Object.defineProperty(object, key, {
            value: value(),
            configurable: true,
            enumerable: true,
            writable: true,
          });
        }
        return object;
      }
      default:
        return undefined;
    }
  };
  return value();
}

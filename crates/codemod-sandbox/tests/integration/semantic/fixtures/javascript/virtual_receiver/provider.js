export function createPublicKey() {
  return new KeyObject();
}

class KeyObject {
  export(options) {
    return options;
  }
}

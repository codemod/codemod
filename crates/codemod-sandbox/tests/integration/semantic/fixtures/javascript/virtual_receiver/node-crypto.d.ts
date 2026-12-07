// The fixture has no installed Node types. The analyzer reads these declarations.
export interface KeyObject {
  export(options: { format: "jwk" }): unknown;
}

export declare function createPublicKey(pem: string): KeyObject;

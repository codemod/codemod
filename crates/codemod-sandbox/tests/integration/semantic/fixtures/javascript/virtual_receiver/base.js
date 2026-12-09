export class Base {
  #jwk;

  publicJwk() {
    this.#jwk ||= this.keyObject().export({ format: "jwk" });
    return this.#jwk;
  }

  keyObject() {
    throw new Error("no implementation");
  }
}

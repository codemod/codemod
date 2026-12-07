import { createPublicKey } from "node:crypto";
import { SigningKey as Base } from "./barrel.js";
import { createPublicKey as makeKey } from "./provider.js";

class KnownKey extends Base {
  keyObject() {
    return makeKey();
  }
}

class LocalLookalike extends Base {
  keyObject() {
    return {
      export() {
        return "not a KeyObject";
      },
    };
  }
}

class NodeKey extends Base {
  keyObject() {
    return createPublicKey("pem");
  }
}

class Decoy {
  keyObject() {
    return makeKey();
  }
  publicJwk() {}
}

const instance = new KnownKey();
const real = instance.publicJwk();
const local = new LocalLookalike().publicJwk();
const node = new NodeKey().publicJwk();
const decoy = new Decoy().publicJwk();
let rebound = instance;
rebound = new LocalLookalike();
const uncertain = rebound.publicJwk();

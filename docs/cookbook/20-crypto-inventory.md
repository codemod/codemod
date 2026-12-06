---
id: 20
title: Crypto inventory, every RSA and ECC use with its key size
language: any (TS, Python, Java, Go)
task: security
apis: [crypto-inventory model (proposed), forEachFile, astGrep rules]
proposed: true
---

# Every RSA/ECC use, with algorithm and key size (crypto inventory)

**Problem:** for a post-quantum migration plan, list every place the code creates or uses RSA or elliptic-curve keys, with the algorithm, curve or key size, across languages.

**Without:** grep for `RSA`, `generateKeyPair`, `ec.SECP256R1` per language and library, then read each hit to find the key size, which often comes from a constant defined elsewhere.

**With:**

```ts
// Proposed: a concept model mapping each crypto library's API onto "algorithm, key size, use".
import crypto from "@codemod-models/crypto-inventory";

return await step("crypto inventory", () =>
  crypto.assets({ algorithms: ["RSA", "ECDSA", "ECDH", "Ed25519"] }).map((a) => ({
    at: `${a.path}:${a.line}`,
    algorithm: a.algorithm,         // "RSA"
    size: a.keySize ?? a.curve,     // 2048 | "P-256"
    use: a.use,                     // keygen | sign | verify | encrypt | key-exchange
    library: a.library,             // node:crypto | cryptography | java.security | crypto/ecdsa
  })),
);

// Today: rules for the common keygen calls, size from the literal when there is one.
const rules = [
  { id: "node-keygen", language: "typescript", rule: { pattern: "generateKeyPair$SYNC($ALG, $OPTS$$$)" } },
  { id: "py-rsa", language: "python", rule: { pattern: "rsa.generate_private_key($$$ARGS)" } },
  { id: "py-ec", language: "python", rule: { pattern: "ec.generate_private_key($CURVE$$$)" } },
  { id: "go-rsa", language: "go", rule: { pattern: "rsa.GenerateKey($R, $BITS)" } },
];
const result = await step(forEachFile({ include: ["**/*.{ts,js,py,go}"] }, astGrep(rules, { findings: true })));
return result.findings?.records.map((r) => `${r.path} [${r.rule}]`);
```

**Output:** `[{ at: "src/auth/keys.ts:22", algorithm: "RSA", size: 2048, use: "keygen", library: "node:crypto" }, { at: "svc/sign.go:40", algorithm: "ECDSA", size: "P-256", use: "sign", library: "crypto/ecdsa" }]`.

**Why:** the inventory is a concept ("an asymmetric key of algorithm X and size Y") spread over many libraries and languages, which is what a concept model encodes once. The model is **proposed**; the published `@codemod/pqc-audit` workflow (recipe 23) does a version of this today.

**See also:** recipe 23, `forEachFile(…, astGrep(rules, { findings: true }))`, recipe 19.

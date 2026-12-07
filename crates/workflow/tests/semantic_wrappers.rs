//! A repo's own wrapper over a library call: from the sink argument inside
//! the wrapper, `crawl([sources, returns])` reaches the wrapper's parameter
//! and the argument at each call site. The other way, `crawl([uses, calls])`
//! from a call-site argument reaches the library call.

mod common;

use common::{output, Harness};
use serde_json::Value;

fn fixtures(h: &Harness) {
    h.write(
        "src/jwt.js",
        r#"
export function sign(payload, key, alg) {
  return lib.sign(payload, key, { algorithm: alg });
}
export const arrowSign = (payload, key, alg) => lib.sign(payload, key, { algorithm: alg });
export const JWT = {
  sign(payload, key, alg) {
    return lib.sign(payload, key, { algorithm: alg });
  },
};
export const Assigned = {};
Assigned.sign = function assignedSign(payload, key, alg) {
  return lib.sign(payload, key, { algorithm: alg });
};
export class StaticJWT {
  static sign(payload, key, alg) {
    return new SignJWT(payload).setProtectedHeader({ alg }).sign(key);
  }
}
"#,
    );
    h.write(
        "src/app.ts",
        r#"
import { sign, arrowSign, JWT, Assigned, StaticJWT } from "./jwt.js";
sign(plainPayload, plainKey, plainAlg);
sign(otherPayload, otherKey, otherAlg);
arrowSign(arrowPayload, arrowKey, "HS256");
JWT.sign(objectPayload, objectKey, "HS256");
Assigned.sign(assignedPayload, assignedKey, "HS256");
StaticJWT.sign(staticPayload, staticKey, "ES256");
"#,
    );
}

#[test]
fn wrapper_call_sites_are_reached_from_the_sink_and_back() {
    let h = Harness::new();
    fixtures(&h);
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { crawl, dataflow } from "codemod/semantic";

const argsOf = (call) => call.field("arguments").children().filter((n) => n.isNamed());

export default async function main() {
  const found = await step(forEachFile({ include: "src/jwt.js" }, async (file) => {
    const root = parse(file).root();
    const { sources, returns } = dataflow("typescript");
    const text = (edges) => [...edges.values()].filter(Boolean).map((e) =>
      `${e.node.text()}:${e.kind}:${e.via}:${e.index ?? ""}:${e.crossing ?? ""}`);
    const back = [];
    for (const call of root.findAll("lib.sign($$$)")) {
      back.push(text(await crawl([sources, returns], argsOf(call)[1])));
    }
    for (const call of root.findAll("$_.sign($K)")) {
      const key = call.getMatch("K");
      if (!key || key.text() !== "key") continue;
      back.push(text(await crawl([sources, returns], key)));
    }
    return { back };
  }));
  const forward = await step(forEachFile({ include: "src/app.ts" }, async (file) => {
    const root = parse(file).root();
    const { uses, calls } = dataflow("typescript");
    const out = [];
    for (const name of ["plainKey", "otherKey", "arrowKey", "objectKey", "assignedKey", "staticKey"]) {
      const node = root.find({ rule: { kind: "identifier", regex: "^" + name + "$" } });
      const reached = await crawl([uses, calls], node);
      out.push([...reached.values()].filter(Boolean).map((e) => e.node.text()));
    }
    return out;
  }));
  if (found.failures.length) throw new Error(found.failures[0].error);
  if (forward.failures.length) throw new Error(forward.failures[0].error);
  return { back: found.outputs[0].back, forward: forward.outputs[0] };
}
"#,
        Value::Null,
    );
    let value = output(&report).unwrap_or_else(|e| panic!("{e}"));
    let back = value["back"].as_array().expect("back");
    // Four lib.sign wrappers (function, arrow, object method, property
    // assignment) plus the jose chain in the static method.
    assert_eq!(back.len(), 5, "{value}");
    for (edges, keys) in back.iter().zip([
        &["plainKey", "otherKey"][..],
        &["arrowKey"],
        &["objectKey"],
        &["assignedKey"],
        &["staticKey"],
    ]) {
        let texts: Vec<&str> = edges
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(
            texts.iter().any(|t| t.contains(":parameter:")),
            "no parameter in {texts:?}"
        );
        for key in keys {
            assert!(
                texts
                    .iter()
                    .any(|t| t.starts_with(&format!("{key}:")) && t.contains(":out")),
                "{key} not reached out of the wrapper: {texts:?}"
            );
        }
    }
    let arrow = back[1].as_array().unwrap();
    assert!(
        !arrow
            .iter()
            .any(|v| v.as_str().unwrap().contains("otherKey")),
        "arrow wrapper saw another function's call site: {arrow:?}"
    );

    let forward = value["forward"].as_array().unwrap();
    let expect = [
        ("plainKey", "lib.sign"),
        ("otherKey", "lib.sign"),
        ("arrowKey", "lib.sign"),
        ("objectKey", "lib.sign"),
        ("assignedKey", "lib.sign"),
        ("staticKey", ".sign(key)"),
    ];
    for ((arg, sink), reached) in expect.iter().zip(forward) {
        let texts: Vec<&str> = reached
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(
            texts.iter().any(|t| t.contains(sink)),
            "{arg} did not reach {sink}: {texts:?}"
        );
    }
    assert!(
        !forward[0]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str() == Some("otherKey")),
        "plainKey came back out at the other call"
    );
}

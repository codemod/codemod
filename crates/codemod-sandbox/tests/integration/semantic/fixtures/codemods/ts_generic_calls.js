// `await post<T>(...)` is a call of `post` in the tree (the await wraps the
// call), so call_expression rules and the call graph agree; `using` and
// `export type *` parse without ERROR nodes.
import { callGraph } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const fn = (root, name) =>
  root.root().find({
    rule: { kind: "function_declaration", has: { field: "name", regex: `^${name}$` } },
  });

const noErrors = (root) =>
  equal(
    root
      .root()
      .findAll({ rule: { kind: "ERROR" } })
      .map((n) => n.text()),
    [],
  );

onFile("auth.ts", () => {
  test("auth.ts has no ERROR nodes", noErrors);

  test("generic calls after await are call_expressions of post and get", (root) => {
    equal(
      root
        .root()
        .findAll({
          rule: {
            kind: "call_expression",
            has: { field: "type_arguments", kind: "type_arguments" },
          },
        })
        .map((call) => [
          call.field("function").text(),
          call.field("type_arguments").text(),
          call.parent().kind(),
        ]),
      [
        ["post", "<LoginResponse>", "await_expression"],
        ["get", "<CommonResponse>", "await_expression"],
      ],
    );
  });

  test("callees of login: post, at the call without the await", (root) => {
    equal(
      callGraph("typescript")
        .callees.get(fn(root, "login"))
        .map((e) => [e.node.field("name").text(), e.site.kind(), e.site.text()]),
      [["post", "call_expression", 'post<LoginResponse>("/login", body)']],
    );
  });

  test("callers of post and get", (root) => {
    const http = callGraph("typescript").callees.get(fn(root, "login"))[0].node.getRoot();
    const callers = (name) =>
      (callGraph("typescript").callers.get(fn(http, name)) ?? []).map((e) => [
        e.node.field("name").text(),
        e.site.field("function").text(),
      ]);
    equal(callers("post"), [["login", "post"]]);
    equal(callers("get"), [["check", "get"]]);
  });
});

onFile("http.ts", () => {
  test("http.ts has no ERROR nodes", noErrors);
});

onFile("syntax.ts", () => {
  test("syntax.ts has no ERROR nodes", noErrors);

  test("export type * and using parse", (root) => {
    const r = root.root();
    equal(
      r.findAll({ rule: { kind: "export_statement", has: { field: "source", kind: "string" } } })
        .length,
      2,
    );
    equal(
      r.findAll({ rule: { kind: "using_declaration" } }).map((n) => n.text()),
      ["using res = open();"],
    );
    equal(
      r
        .findAll({ rule: { kind: "call_expression" } })
        .map((n) => n.field("function").text())
        .filter((name) => name === "using").length,
      2,
    );
  });
});

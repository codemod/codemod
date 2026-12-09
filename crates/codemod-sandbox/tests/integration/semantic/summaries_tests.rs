//! Values followed across calls with per-function summaries (`sources` and
//! `uses` cut where a callee doesn't return a value; `calls` and `returns`
//! step across calls without leaking between callers): one small fixture per
//! language, run in file and workspace scope. The cases are named in the
//! codemods.

jssg_test! {
    name: typescript_summaries_workspace,
    fixture: "typescript/summaries",
    codemod: "summaries_ts.js",
    targets: ["app.ts"],
    scope: workspace,
}

jssg_test! {
    name: typescript_summaries_file,
    fixture: "typescript/summaries",
    codemod: "summaries_ts_file.js",
    targets: ["app.ts"],
    scope: file,
}

jssg_test! {
    name: python_summaries_workspace,
    fixture: "python/summaries",
    codemod: "summaries_py.js",
    targets: ["app.py"],
    scope: workspace,
}

jssg_test! {
    name: python_summaries_file,
    fixture: "python/summaries",
    codemod: "summaries_py_file.js",
    targets: ["app.py"],
    scope: file,
}

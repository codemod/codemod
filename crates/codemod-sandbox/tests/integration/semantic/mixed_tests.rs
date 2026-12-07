//! Python and TypeScript under one provider, as in a workflow step: every
//! target shares it, so the first target's language makes its provider
//! first. Run both ways round.

jssg_test! {
    name: python_then_typescript,
    fixture: "mixed",
    codemod: "mixed_languages.js",
    targets: ["shop/orders.py", "web/orders.ts"],
    scope: mixed,
}

jssg_test! {
    name: typescript_then_python,
    fixture: "mixed",
    codemod: "mixed_languages.js",
    targets: ["web/orders.ts", "shop/orders.py"],
    scope: mixed,
}

//! Python semantic analysis: one test per fixture.

jssg_test! {
    name: one_file,
    fixture: "python/one_file",
    codemod: "py_one_file.js",
    targets: ["input.py"],
    scope: file,
}

jssg_test! {
    name: cross_file,
    fixture: "python/cross_file",
    codemod: "py_cross_file.js",
    targets: ["main.py"],
    scope: workspace,
    preprocess: ["main.py"],
}

// The run tells the provider about no file: references still reach the
// importing module the step is running on.
jssg_test! {
    name: cross_file_with_nothing_preprocessed,
    fixture: "python/cross_file",
    codemod: "py_cross_file.js",
    targets: ["main.py"],
    scope: workspace,
}

jssg_test! {
    name: references_only_through_imports,
    fixture: "python/false_positive_references",
    codemod: "py_false_positive_references.js",
    targets: ["app.py", "models.py"],
    scope: workspace,
    preprocess: ["really_imports.py", "models.py"],
}

jssg_test! {
    name: django_views_services_and_tasks,
    fixture: "python/django_flow",
    codemod: "py_django.js",
    targets: ["shop/services.py", "shop/api.py"],
    scope: workspace,
}

jssg_test! {
    name: fastapi,
    fixture: "python/fastapi_flow",
    codemod: "py_fastapi.js",
    targets: ["app/main.py", "app/repository.py"],
    scope: workspace,
}

jssg_test! {
    name: codemod_sql_taint_to_parameterized_queries,
    fixture: "python/django_flow",
    codemod: "py_sql_taint.js",
    target: "shop/views.py",
    scope: workspace,
    expected_dir: "python/django_flow_expected",
}

jssg_test! {
    name: through_values,
    fixture: "python/through_values",
    codemod: "py_through_values.js",
    targets: ["app.py"],
    scope: workspace,
}

jssg_test! {
    name: star_imports,
    fixture: "python/star_imports",
    codemod: "py_star_imports.js",
    targets: [
        "main.py",
        "shapes/circle.py",
        "services/b/app/views.py",
        "services/b/app/db.py",
    ],
    scope: workspace,
}

jssg_test! {
    name: orm_and_inferred_types,
    fixture: "python/orm_types",
    codemod: "py_orm_types.js",
    targets: ["api/tasks/generate_conversation_summary_task.py", "shop/views.py"],
    scope: workspace,
}

// Member lookups through receiver types ty has no answer for (`self.repo`,
// factories, generics, a Protocol's one implementation, an ORM result).
jssg_test! {
    name: receiver_types,
    fixture: "python/receiver_types",
    codemod: "py_receiver_types.js",
    targets: ["svc.py", "repo.py", "task.py"],
    scope: workspace,
}

// Ranges after emoji, CJK, combining marks and full-width names: UTF-8
// byte offsets on char boundaries that slice back to the node's text. The
// provider a workflow step gets, so ty answers typeOf.
jssg_test! {
    name: non_ascii_ranges,
    fixture: "python/non_ascii",
    codemod: "py_non_ascii.js",
    targets: ["pkg/core.py", "app/main.py"],
    scope: mixed,
}

// Celery / FastAPI queued calls (via "queue") and the statement behind a
// return or assign edge.
jssg_test! {
    name: queued_calls_and_statements,
    fixture: "python/queued_calls",
    codemod: "py_queued_calls.js",
    targets: ["routes.py"],
    scope: workspace,
}

//! Lockfile, range and registry inputs that once lost packages, read wrong
//! or panicked: pnpm peer and patch suffixes, Python requirements split by
//! environment markers, Poetry constraint syntax and PyPI version order.

use super::*;

/// Every node, sorted, so a duplicate or garbage node shows.
fn nodes(graph: &Graph) -> Vec<String> {
    let mut nodes: Vec<String> = (0..graph.nodes.len()).map(|id| graph.label(id)).collect();
    nodes.sort();
    nodes
}

/// Every edge from `name@version`, sorted.
fn edges_from(graph: Graph, name: &str, version: &str) -> Vec<String> {
    let from = graph
        .find(Ecosystem::Npm, name, version)
        .or_else(|| graph.find(Ecosystem::Pypi, name, version))
        .unwrap_or_else(|| panic!("no node {name}@{version}"));
    let edges: Vec<usize> = (0..graph.edges.len())
        .filter(|&index| graph.edges[index].from == from)
        .collect();
    let mut edges = described(&Walk::new(graph), edges);
    edges.sort();
    edges
}

const PNPM_V9_PEERS: &str = r#"
lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      react:
        specifier: ^18.2.0
        version: 18.2.0
      react-dom:
        specifier: ^18.2.0
        version: 18.2.0(react@18.2.0)
      '@emotion/react':
        specifier: ^11.11.0
        version: 11.11.0(@types/react@18.2.0)(react@18.2.0)
      lodash:
        specifier: ^4.17.21
        version: 4.17.21(patch_hash=abc123)
      ui:
        specifier: ^1.0.0
        version: 1.0.0(react-dom@18.2.0(react@18.2.0))(react@18.2.0)
      old-ui:
        specifier: npm:ui@^1.0.0
        version: ui@1.0.0(react-dom@18.2.0(react@18.2.0))(react@18.2.0)
packages:
  react@18.2.0: {}
  react-dom@18.2.0:
    peerDependencies:
      react: ^18.2.0
  '@types/react@18.2.0': {}
  '@emotion/react@11.11.0':
    peerDependencies:
      '@types/react': '*'
      react: '>=16.8.0'
  lodash@4.17.21: {}
  ui@1.0.0:
    dependencies:
      clsx: ^2.0.0
    peerDependencies:
      react: ^18
      react-dom: ^18
  clsx@2.1.0: {}
snapshots:
  react@18.2.0: {}
  react-dom@18.2.0(react@18.2.0):
    dependencies:
      react: 18.2.0
  '@types/react@18.2.0': {}
  '@emotion/react@11.11.0(@types/react@18.2.0)(react@18.2.0)':
    dependencies:
      '@types/react': 18.2.0
      react: 18.2.0
  lodash@4.17.21(patch_hash=abc123): {}
  ui@1.0.0(react-dom@18.2.0(react@18.2.0))(react@18.2.0):
    dependencies:
      clsx: 2.1.0
      react: 18.2.0
      react-dom: 18.2.0(react@18.2.0)
  clsx@2.1.0: {}
"#;

fn pnpm_v9_peers() -> Graph {
    lockfiles::pnpm(PNPM_V9_PEERS, &|path| {
        (path == "package.json").then(|| r#"{ "name": "app", "version": "1.0.0" }"#.into())
    })
    .unwrap()
}

#[test]
fn pnpm_v9_peer_and_patch_suffixes_are_one_node_per_package_version() {
    assert_eq!(
        nodes(&pnpm_v9_peers()),
        [
            "@emotion/react@11.11.0",
            "@types/react@18.2.0",
            "app@1.0.0",
            "clsx@2.1.0",
            "lodash@4.17.21",
            "react-dom@18.2.0",
            "react@18.2.0",
            "ui@1.0.0",
        ]
    );
}

#[test]
fn pnpm_v9_importer_versions_with_nested_peer_suffixes_resolve() {
    let mut dependencies = workspace_dependencies(pnpm_v9_peers(), &[]);
    dependencies.sort();
    assert_eq!(
        dependencies,
        [
            "app@1.0.0 prod @emotion/react@11.11.0 ^11.11.0",
            "app@1.0.0 prod lodash@4.17.21 ^4.17.21",
            "app@1.0.0 prod react-dom@18.2.0 ^18.2.0",
            "app@1.0.0 prod react@18.2.0 ^18.2.0",
            "app@1.0.0 prod ui@1.0.0 ^1.0.0",
            "app@1.0.0 prod ui@1.0.0 npm:ui@^1.0.0",
        ]
    );
}

#[test]
fn pnpm_v9_snapshot_edges_with_nested_peer_suffixes_keep_declared_ranges() {
    assert_eq!(
        edges_from(pnpm_v9_peers(), "ui", "1.0.0"),
        [
            "ui@1.0.0 peer react-dom@18.2.0 ^18",
            "ui@1.0.0 peer react@18.2.0 ^18",
            "ui@1.0.0 prod clsx@2.1.0 ^2.0.0",
        ]
    );
    assert_eq!(
        edges_from(pnpm_v9_peers(), "@emotion/react", "11.11.0"),
        [
            "@emotion/react@11.11.0 peer @types/react@18.2.0 *",
            "@emotion/react@11.11.0 peer react@18.2.0 >=16.8.0",
        ]
    );
}

/// One package installed twice with different peers is one node with an
/// edge to each peer it was installed with.
#[test]
fn pnpm_v9_copies_of_a_package_with_different_peers_are_one_node() {
    let lock = r#"
lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      table:
        specifier: ^3.0.0
        version: 3.2.5(react@18.3.1)
  legacy:
    dependencies:
      table:
        specifier: ^3.0.0
        version: 3.2.5(react@17.0.2)
packages:
  table@3.2.5:
    peerDependencies:
      react: '>=17'
  react@17.0.2: {}
  react@18.3.1: {}
snapshots:
  table@3.2.5(react@17.0.2):
    dependencies:
      react: 17.0.2
  table@3.2.5(react@18.3.1):
    dependencies:
      react: 18.3.1
  react@17.0.2: {}
  react@18.3.1: {}
"#;
    let graph = lockfiles::pnpm(lock, &|path| match path {
        "package.json" => Some(r#"{ "name": "app" }"#.into()),
        "legacy/package.json" => Some(r#"{ "name": "legacy" }"#.into()),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        nodes(&graph),
        [
            "app@0.0.0-use.local",
            "legacy@0.0.0-use.local",
            "react@17.0.2",
            "react@18.3.1",
            "table@3.2.5",
        ]
    );
    assert_eq!(
        edges_from(graph, "table", "3.2.5"),
        [
            "table@3.2.5 peer react@17.0.2 >=17",
            "table@3.2.5 peer react@18.3.1 >=17",
        ]
    );
}

#[test]
fn pnpm_v6_keys_with_nested_peer_and_patch_suffixes_are_one_node_each() {
    let lock = r#"
lockfileVersion: '6.0'
dependencies:
  ui:
    specifier: ^1.0.0
    version: 1.0.0(react-dom@18.2.0(react@18.2.0))(react@18.2.0)
  lodash:
    specifier: ^4.17.21
    version: 4.17.21(patch_hash=abc123)
packages:
  /react@18.2.0:
    resolution: {integrity: sha512-r}
  /react-dom@18.2.0(react@18.2.0):
    resolution: {integrity: sha512-d}
    dependencies:
      react: 18.2.0
    peerDependencies:
      react: ^18.2.0
  /lodash@4.17.21(patch_hash=abc123):
    resolution: {integrity: sha512-l}
  github.com/user/repo/abc123:
    resolution: {tarball: https://codeload.github.com/user/repo/tar.gz/abc123}
  /ui@1.0.0(react-dom@18.2.0(react@18.2.0))(react@18.2.0):
    resolution: {integrity: sha512-u}
    dependencies:
      react: 18.2.0
      react-dom: 18.2.0(react@18.2.0)
    peerDependencies:
      react: ^18
      react-dom: ^18
"#;
    let graph = lockfiles::pnpm(lock, &|path| {
        (path == "package.json").then(|| r#"{ "name": "app" }"#.into())
    })
    .unwrap();
    assert_eq!(
        nodes(&graph),
        [
            "app@0.0.0-use.local",
            "lodash@4.17.21",
            "react-dom@18.2.0",
            "react@18.2.0",
            "ui@1.0.0",
        ]
    );
    assert_eq!(
        edges_from(graph, "ui", "1.0.0"),
        [
            "ui@1.0.0 peer react-dom@18.2.0 ^18",
            "ui@1.0.0 peer react@18.2.0 ^18",
        ]
    );
}

/// Lockfile 5 keys are `/name/version`, with peers after `_` (a scoped
/// peer's `/` written `+`).
#[test]
fn pnpm_v5_keys_with_peer_suffixes_are_one_node_each() {
    let lock = r#"
lockfileVersion: 5.4
specifiers:
  '@emotion/react': ^11.11.0
  react: ^18.2.0
dependencies:
  '@emotion/react': 11.11.0_@types+react@18.2.0+react@18.2.0
  react: 18.2.0
packages:
  /react/18.2.0:
    resolution: {integrity: sha512-r}
  /@types/react/18.2.0:
    resolution: {integrity: sha512-t}
  /@emotion/react/11.11.0_@types+react@18.2.0+react@18.2.0:
    resolution: {integrity: sha512-e}
    dependencies:
      '@types/react': 18.2.0
      react: 18.2.0
    peerDependencies:
      '@types/react': '*'
      react: '>=16.8.0'
"#;
    let graph = lockfiles::pnpm(lock, &|path| {
        (path == "package.json").then(|| r#"{ "name": "app" }"#.into())
    })
    .unwrap();
    assert_eq!(
        nodes(&graph),
        [
            "@emotion/react@11.11.0",
            "@types/react@18.2.0",
            "app@0.0.0-use.local",
            "react@18.2.0",
        ]
    );
    let mut dependencies = workspace_dependencies(graph, &[]);
    dependencies.sort();
    assert_eq!(
        dependencies,
        [
            "app@0.0.0-use.local prod @emotion/react@11.11.0 ^11.11.0",
            "app@0.0.0-use.local prod react@18.2.0 ^18.2.0",
        ]
    );
}

/// uv lists a package once per environment marker when the markers pick
/// different versions; each edge keeps the requirement its version meets.
#[test]
fn a_uv_requirement_split_by_markers_keeps_each_range_on_its_own_edge() {
    let lock = r#"
version = 1

[[package]]
name = "app"
version = "0.1.0"
source = { editable = "." }
dependencies = [
    { name = "numpy", version = "1.24.4", source = { registry = "https://pypi.org/simple" }, marker = "python_full_version < '3.9'" },
    { name = "numpy", version = "1.26.4", source = { registry = "https://pypi.org/simple" }, marker = "python_full_version >= '3.9'" },
    { name = "requests" },
]

[package.metadata]
requires-dist = [
    { name = "numpy", marker = "python_full_version < '3.9'", specifier = "==1.24.4" },
    { name = "numpy", marker = "python_full_version >= '3.9'", specifier = "==1.26.4" },
    { name = "requests", marker = "python_full_version < '3.9'", specifier = ">=2.20" },
    { name = "requests", marker = "python_full_version >= '3.9'", specifier = ">=2.31" },
]

[[package]]
name = "numpy"
version = "1.24.4"
source = { registry = "https://pypi.org/simple" }

[[package]]
name = "numpy"
version = "1.26.4"
source = { registry = "https://pypi.org/simple" }

[[package]]
name = "requests"
version = "2.32.3"
source = { registry = "https://pypi.org/simple" }
"#;
    let mut dependencies = workspace_dependencies(lockfiles::uv(lock).unwrap(), &[]);
    dependencies.sort();
    assert_eq!(
        dependencies,
        [
            "app@0.1.0 prod numpy@1.24.4 ==1.24.4",
            "app@0.1.0 prod numpy@1.26.4 ==1.26.4",
            "app@0.1.0 prod requests@2.32.3 >=2.20 || >=2.31",
        ]
    );
}

/// A PEP 621 dependency listed once per environment marker is one edge per
/// locked version, and requirements that land on the same version keep
/// every range.
#[test]
fn a_pyproject_requirement_split_by_markers_keeps_every_range() {
    let lock = r#"
[[package]]
name = "numpy"
version = "1.24.4"

[[package]]
name = "numpy"
version = "1.26.4"

[[package]]
name = "requests"
version = "2.32.3"
"#;
    let pyproject = r#"
[project]
name = "app"
version = "1.0.0"
dependencies = [
    "numpy==1.24.4; python_version < '3.9'",
    "numpy==1.26.4; python_version >= '3.9'",
    "requests>=2.20; python_version < '3.9'",
    "requests>=2.31; python_version >= '3.9'",
]
"#;
    let graph = lockfiles::poetry(lock, &|path| {
        (path == "pyproject.toml").then(|| pyproject.to_string())
    })
    .unwrap();
    let mut dependencies = workspace_dependencies(graph, &[]);
    dependencies.sort();
    assert_eq!(
        dependencies,
        [
            "app@1.0.0 prod numpy@1.24.4 ==1.24.4",
            "app@1.0.0 prod numpy@1.26.4 ==1.26.4",
            "app@1.0.0 prod requests@2.32.3 >=2.20 || >=2.31",
        ]
    );
}

#[test]
fn poetry_space_and_comma_separated_clauses_must_all_hold() {
    use codemod_deps::semver::satisfies;
    let check = |range, version| satisfies(Ecosystem::Pypi, range, version);
    assert_eq!(
        [
            check(">=1.2 <2.0", "1.5"),
            check(">=1.2 <2.0", "2.0"),
            check(">=1.2 <2.0", "1.1"),
            check(">= 1.2, < 2.0", "1.9"),
            check(">= 1.2, < 2.0", "2.1"),
            check(">=1.2,<2.0 !=1.5", "1.5"),
            check("~= 1.4", "1.9"),
            check("^ 1.2", "1.9"),
        ],
        [
            Some(true),
            Some(false),
            Some(false),
            Some(true),
            Some(false),
            Some(false),
            Some(true),
            Some(true),
        ]
    );
}

#[test]
fn poetry_single_and_double_bars_are_alternatives() {
    use codemod_deps::semver::satisfies;
    let check = |range, version| satisfies(Ecosystem::Pypi, range, version);
    assert_eq!(
        [
            check("^1.2 | ^3.0", "3.1"),
            check("^1.2 | ^3.0", "2.0"),
            check("^1.2 || ^3.0", "1.4"),
            check(">=1.0 <1.5 || >=2.0 <2.5", "2.2"),
            check(">=1.0 <1.5 || >=2.0 <2.5", "1.7"),
        ],
        [Some(true), Some(false), Some(true), Some(true), Some(false)]
    );
}

#[test]
fn poetry_carets_tildes_and_wildcards_read_as_their_bounds() {
    use codemod_deps::semver::satisfies;
    let check = |range, version| satisfies(Ecosystem::Pypi, range, version);
    assert_eq!(
        [
            check("^0.2.3", "0.2.9"),
            check("^0.2.3", "0.3.0"),
            check("^0.0.3", "0.0.4"),
            check("~1", "1.9"),
            check("~1", "2.0"),
            check("1.2.*", "1.2.9"),
            check("1.2.*", "1.3"),
            check("==1.*", "1.7"),
            check("!=1.2.*", "1.2.1"),
            check("*", "4.0"),
        ],
        [
            Some(true),
            Some(false),
            Some(false),
            Some(true),
            Some(false),
            Some(true),
            Some(false),
            Some(true),
            Some(false),
            Some(true),
        ]
    );
}

#[test]
fn the_lowest_version_of_a_poetry_range_follows_its_clauses() {
    use codemod_deps::semver::{major, min_version, valid_range};
    let pypi = Ecosystem::Pypi;
    assert_eq!(min_version(pypi, ">=1.2 <2.0").as_deref(), Some("1.2"));
    assert_eq!(min_version(pypi, ">= 1.2, < 2.0").as_deref(), Some("1.2"));
    assert_eq!(min_version(pypi, ">=1.0,>=1.4").as_deref(), Some("1.4"));
    assert_eq!(min_version(pypi, "^2.1 | ^1.4").as_deref(), Some("1.4"));
    assert_eq!(min_version(pypi, "1.2.*").as_deref(), Some("1.2"));
    assert_eq!(min_version(pypi, "<2"), None);
    assert_eq!(major(pypi, ">=1.2 <2.0"), Some(1));
    assert!(valid_range(pypi, ">=1.2 <2.0"));
    assert!(valid_range(pypi, "^1.2 | ^2"));
}

/// Releases with versions PEP 440 cannot read sort after the ones it can,
/// by text, and sorting never panics on the mix.
#[test]
fn pypi_releases_sort_in_pep_440_order_with_unreadable_versions_last() {
    let release = |version: &str| Release {
        version: version.to_string(),
        yanked: false,
        dependencies: Vec::new(),
    };
    let order = |releases: &[Release]| -> Vec<String> {
        describe(Ecosystem::Pypi, "x", releases)["versions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["version"].as_str().unwrap().to_string())
            .collect()
    };
    let small: Vec<Release> = [
        "2.0",
        "x",
        "1.0.dev0",
        "1.0",
        "1.0.post1",
        "1.0rc1",
        "1.0+local",
        "1!0.1",
        "abc",
        "1.0.0",
    ]
    .map(release)
    .to_vec();
    assert_eq!(
        order(&small),
        [
            "1.0.dev0",
            "1.0rc1",
            "1.0",
            "1.0.0",
            "1.0+local",
            "1.0.post1",
            "2.0",
            "1!0.1",
            "abc",
            "x"
        ]
    );

    // Text order between readable and unreadable versions is not
    // transitive (`10.0` < `3x` < `5.0` < `10.0`): it used to panic.
    let many: Vec<Release> = (0..200)
        .rev()
        .flat_map(|i| [format!("{i}.0"), format!("{i}x"), format!("{i}.0rc1")])
        .map(|version| release(&version))
        .collect();
    let sorted = order(&many);
    assert_eq!(sorted.len(), 600);
    assert_eq!(sorted[..3], ["0.0rc1", "0.0", "1.0rc1"]);
    assert_eq!(sorted[399], "199.0");
    assert_eq!(sorted[400..403], ["0x", "100x", "101x"]);
}

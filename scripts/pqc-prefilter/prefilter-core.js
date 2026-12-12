// pqc-audit prefilter: which code files can hold a finding, and the cheap
// import-graph closure around them. No parser, no semantic provider: regexes
// over file text. Self-contained so the same function runs in a standalone
// measurement script and inside the pqc-audit workflow.
//
// pqcPrefilter(files, options) where files is [{ path, text }] (repo-relative
// paths, code files only) and options:
//   modules: { js: string[], rust: string[], py: string[] }  modeled modules
//   extraCandidates: string[]   files to count as candidates anyway (e.g. the
//                               scan-crypto candidate files of step 2)
//   callerHops: number (2)      importers followed from the candidates
//   importHops: number (1)      imports followed from the candidates
//   packages: [{ dir, name }]   workspace package.json names (JS bare imports)
// returns { candidates, closure, hops: [{ importers, imports, size }], edges }
function pqcPrefilter(files, options = {}) {
  const callerHops = options.callerHops ?? 2;
  const importHops = options.importHops ?? 1;
  const mods = options.modules ?? { js: [], rust: [], py: [] };
  const byPath = new Map(files.map((f) => [f.path, f]));
  const lang = (p) =>
    /\.(?:[cm]?[jt]sx?)$/.test(p) ? "js" : /\.rs$/.test(p) ? "rust" : /\.py$/.test(p) ? "py" : null;
  const dirname = (p) => (p.includes("/") ? p.slice(0, p.lastIndexOf("/")) : "");
  const norm = (p) => {
    const out = [];
    for (const part of p.split("/")) {
      if (part === "" || part === ".") continue;
      if (part === "..") out.pop();
      else out.push(part);
    }
    return out.join("/");
  };
  const join = (a, b) => norm(a ? `${a}/${b}` : b);

  // ---------- candidates ----------
  const jsMods = new Set(mods.js);
  const NODE_CRYPTO = new Set([
    "crypto",
    "node:crypto",
    "tls",
    "node:tls",
    "https",
    "node:https",
    "http2",
    "node:http2",
    "constants",
    "node:constants",
  ]);
  const JS_TOKENS =
    /\bcrypto\.subtle\b|\bsubtle\s*\.\s*(?:sign|verify|generateKey|importKey|exportKey|deriveKey|deriveBits|encrypt|decrypt|wrapKey|unwrapKey)\b|["']?\bkty["']?\s*:|\b(?:createSign|createVerify|generateKeyPair(?:Sync)?|publicEncrypt|privateDecrypt|privateEncrypt|publicDecrypt|createECDH|createPrivateKey|createPublicKey|createDiffieHellman|getDiffieHellman|diffieHellman|X509Certificate|createSecureContext|generatePrime|getCurves)\b/;
  const jsSpecifiers = (text) => {
    const out = [];
    const re =
      /(?:\bimport\s*(?:type\s+)?(?:[\w$*{}\s,]+?\s*from\s*)?|\bexport\s+(?:type\s+)?[\w$*{}\s,]*?\s*from\s*|\brequire\s*\(\s*|\bimport\s*\(\s*|\bjest\.mock\s*\(\s*)["'`]([^"'`\n]+)["'`]/g;
    for (let m; (m = re.exec(text)); ) out.push(m[1]);
    return out;
  };
  // node:crypto, tls and https are used for hashes, random ids and plain
  // requests far more than for keys: they count only next to a key word.
  const NODE_KEY_WORDS =
    /\b(?:sign|verify|KeyObject|webcrypto|subtle|ECDH|DiffieHellman|X509|[Cc]ertificate|publicKey|privateKey|generateKey\w*|createSign|createVerify|key|cert|pfx|passphrase|ca|ciphers|ecdhCurve|secureContext|SecureContext|getCurves|constants)\b/;
  const jsCryptoSpec = (s, text) =>
    NODE_CRYPTO.has(s)
      ? NODE_KEY_WORDS.test(text)
      : jsMods.has(s) || [...jsMods].some((m) => s.startsWith(`${m}/`));
  const rustMods = mods.rust.filter(Boolean);
  const rustRe = rustMods.length
    ? new RegExp(
        `(?:\\buse\\s+(?:::)?|\\bextern\\s+crate\\s+|[^\\w:]|^)(?:${rustMods.map((m) => m.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|")})(?:::|\\s*;|\\s+as\\b)`,
        "m",
      )
    : null;
  const pyMods = new Set(mods.py);
  const pyImports = (text) => {
    const out = [];
    for (const m of text.matchAll(/^[ \t]*import[ \t]+([^\n#]+)/gm))
      for (const part of m[1].split(",")) {
        const name = part.trim().split(/\s+/)[0];
        if (name) out.push({ module: name, names: [] });
      }
    for (const m of text.matchAll(
      /^[ \t]*from[ \t]+(\.*[\w.]*)[ \t]+import[ \t]+(\([^)]*\)|[^\n#]+)/gm,
    )) {
      const names = m[2]
        .replace(/[()\\\n]/g, " ")
        .split(",")
        .map((n) => n.trim().split(/\s+/)[0])
        .filter(Boolean);
      out.push({ module: m[1], names });
    }
    return out;
  };
  const pyCrypto = (module) => {
    if (!module || module.startsWith(".")) return false;
    const parts = module.split(".");
    for (let i = parts.length; i > 0; i--) if (pyMods.has(parts.slice(0, i).join("."))) return true;
    return false;
  };

  const parsed = new Map();
  const candidates = new Set(options.extraCandidates?.filter((p) => byPath.has(p)) ?? []);
  for (const f of files) {
    const l = lang(f.path);
    if (!l) continue;
    if (l === "js") {
      const specs = jsSpecifiers(f.text);
      parsed.set(f.path, { lang: l, specs });
      if (specs.some((s) => jsCryptoSpec(s, f.text)) || JS_TOKENS.test(f.text))
        candidates.add(f.path);
    } else if (l === "py") {
      const imports = pyImports(f.text);
      parsed.set(f.path, { lang: l, imports });
      if (
        imports.some((i) => pyCrypto(i.module) || i.names.some((n) => pyCrypto(`${i.module}.${n}`)))
      )
        candidates.add(f.path);
    } else {
      parsed.set(f.path, { lang: l });
      if (rustRe && rustRe.test(f.text)) candidates.add(f.path);
    }
  }

  if (callerHops <= 0 && importHops <= 0)
    return {
      candidates: [...candidates].sort(),
      closure: [...candidates].sort(),
      hops: [],
      edges: 0,
    };

  // ---------- import graph (cheap resolution) ----------
  const JS_EXT = [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".d.ts"];
  const probeJs = (base) => {
    if (byPath.has(base)) return base;
    const swapped = base.replace(/\.(m|c)?js$/, (_, x) => `.${x ?? ""}ts`);
    if (swapped !== base && byPath.has(swapped)) return swapped;
    if (/\.jsx$/.test(base) && byPath.has(base.replace(/\.jsx$/, ".tsx")))
      return base.replace(/\.jsx$/, ".tsx");
    for (const ext of JS_EXT) if (byPath.has(base + ext)) return base + ext;
    for (const ext of JS_EXT) if (byPath.has(`${base}/index${ext}`)) return `${base}/index${ext}`;
    return null;
  };
  const pkgs = (options.packages ?? []).slice().sort((a, b) => b.name.length - a.name.length);
  const resolveJs = (from, spec) => {
    if (spec.startsWith(".")) return probeJs(join(dirname(from), spec));
    if (spec.startsWith("/")) return probeJs(norm(spec));
    for (const p of pkgs) {
      if (spec !== p.name && !spec.startsWith(`${p.name}/`)) continue;
      const sub = spec.slice(p.name.length + 1);
      const dir = p.dir;
      if (!sub)
        return (
          probeJs(join(dir, "src/index")) ??
          probeJs(join(dir, "index")) ??
          probeJs(join(dir, "src/main")) ??
          probeJs(join(dir, "lib/index"))
        );
      return (
        probeJs(join(dir, sub)) ??
        probeJs(join(dir, `src/${sub}`)) ??
        probeJs(join(dir, `lib/${sub}`))
      );
    }
    // Path aliases: "@/x", "~/x", "src/x" relative to an ancestor holding src/.
    const m = /^(?:@|~|#)\/(.*)$/.exec(spec);
    if (m) {
      for (let d = dirname(from); ; d = dirname(d)) {
        const hit = probeJs(join(d, `src/${m[1]}`)) ?? probeJs(join(d, m[1]));
        if (hit) return hit;
        if (!d) break;
      }
    }
    return null;
  };

  // Python: dotted module name -> file, for every source root guess.
  const pyByModule = new Map();
  const pyFiles = files.filter((f) => lang(f.path) === "py").map((f) => f.path);
  for (const p of pyFiles) {
    const parts = p
      .replace(/\.py$/, "")
      .replace(/(^|\/)__init__$/, "")
      .split("/")
      .filter(Boolean);
    // Every suffix is a possible module name (src layouts, nested roots):
    // over-connecting only widens the closure.
    for (let i = 0; i < parts.length; i++) {
      const name = parts.slice(i).join(".");
      if (!pyByModule.has(name)) pyByModule.set(name, []);
      pyByModule.get(name).push(p);
    }
  }
  const resolvePy = (from, imp) => {
    let base = imp.module;
    if (base.startsWith(".")) {
      const dots = /^\.+/.exec(base)[0].length;
      let pkg = dirname(from);
      for (let i = 1; i < dots; i++) pkg = dirname(pkg);
      const rest = base.slice(dots);
      const out = [];
      const target = rest ? join(pkg, rest.replace(/\./g, "/")) : pkg;
      for (const cand of [`${target}.py`, `${target}/__init__.py`])
        if (byPath.has(cand)) out.push(cand);
      for (const n of imp.names)
        for (const cand of [`${target}/${n}.py`, `${target}/${n}/__init__.py`])
          if (byPath.has(cand)) out.push(cand);
      return out;
    }
    const out = [];
    const parts = base.split(".");
    for (let i = parts.length; i > 0; i--) {
      const hit = pyByModule.get(parts.slice(0, i).join("."));
      if (hit) {
        out.push(...hit);
        break;
      }
    }
    for (const n of imp.names) out.push(...(pyByModule.get(`${base}.${n}`) ?? []));
    return out;
  };

  // Rust: crate roots, each file's module name; edges by name mention.
  const rsFiles = files.filter((f) => lang(f.path) === "rust");
  const crateDirs = (options.cargoDirs ?? []).slice().sort((a, b) => b.length - a.length);
  const crateOf = (p) => crateDirs.find((d) => d === "" || p === d || p.startsWith(`${d}/`)) ?? "";
  const rsInfo = new Map();
  const rsByCrate = new Map();
  for (const f of rsFiles) {
    const crate = crateOf(f.path);
    const base = f.path.split("/").pop().replace(/\.rs$/, "");
    const seg = base === "mod" ? dirname(f.path).split("/").pop() : base;
    const root = base === "lib" || base === "main" || base === "build";
    rsInfo.set(f.path, { crate, seg, root });
    if (!rsByCrate.has(crate)) rsByCrate.set(crate, []);
    rsByCrate.get(crate).push(f.path);
  }
  const crateNames = new Map(
    (options.crateNames ?? []).map(({ dir, name }) => [name.replace(/-/g, "_"), dir]),
  );

  const imports = new Map();
  const importers = new Map();
  const edge = (a, b) => {
    if (!b || a === b) return;
    if (!imports.has(a)) imports.set(a, new Set());
    imports.get(a).add(b);
    if (!importers.has(b)) importers.set(b, new Set());
    importers.get(b).add(a);
  };
  for (const f of files) {
    const info = parsed.get(f.path);
    if (!info) continue;
    if (info.lang === "js") for (const s of info.specs) edge(f.path, resolveJs(f.path, s));
    else if (info.lang === "py")
      for (const imp of info.imports) for (const t of resolvePy(f.path, imp)) edge(f.path, t);
  }
  // Rust: a file depends on a same-crate file whose module segment it names
  // in a path (`seg::`, `::seg`, `mod seg`, `{.., seg, ..}`), and on another
  // workspace crate's files when it names that crate.
  const wordsOf = (text) => {
    const set = new Set();
    // Path heads (`seg::`, not `Type::seg`), `mod seg`, and every name in a `use`.
    for (const m of text.matchAll(/\bmod\s+([A-Za-z_]\w*)|(?<![\w:])([A-Za-z_]\w*)\s*::/g))
      set.add(m[1] ?? m[2]);
    for (const m of text.matchAll(/\buse\s+([^;]+);/g))
      for (const w of m[1].matchAll(/[A-Za-z_]\w*/g)) set.add(w[0]);
    return set;
  };
  for (const f of rsFiles) {
    const me = rsInfo.get(f.path);
    const words = wordsOf(f.text);
    for (const other of rsByCrate.get(me.crate) ?? []) {
      const o = rsInfo.get(other);
      if (other === f.path || o.root) continue;
      if (words.has(o.seg)) edge(f.path, other);
    }
    for (const [name, dir] of crateNames) {
      if (dir === me.crate || !words.has(name)) continue;
      for (const other of rsByCrate.get(dir) ?? []) {
        const o = rsInfo.get(other);
        if (o.root || words.has(o.seg)) edge(f.path, other);
      }
    }
    // Every file is reachable from its crate root (mod tree).
    if (!me.root)
      for (const r of (rsByCrate.get(me.crate) ?? []).filter((p) => rsInfo.get(p).root))
        edge(r, f.path);
  }

  // ---------- closure ----------
  const closure = new Set(candidates);
  const hops = [];
  let up = new Set(candidates),
    down = new Set(candidates);
  for (let h = 1; h <= Math.max(callerHops, importHops); h++) {
    const nextUp = new Set(),
      nextDown = new Set();
    if (h <= callerHops)
      for (const p of up)
        for (const q of importers.get(p) ?? [])
          if (!closure.has(q)) {
            closure.add(q);
            nextUp.add(q);
          }
    if (h <= importHops)
      for (const p of down)
        for (const q of imports.get(p) ?? [])
          if (!closure.has(q)) {
            closure.add(q);
            nextDown.add(q);
          }
    hops.push({ hop: h, importers: nextUp.size, imports: nextDown.size, size: closure.size });
    up = nextUp;
    down = nextDown;
  }
  let edgeCount = 0;
  for (const s of imports.values()) edgeCount += s.size;
  return {
    candidates: [...candidates].sort(),
    closure: [...closure].sort(),
    hops,
    edges: edgeCount,
  };
}

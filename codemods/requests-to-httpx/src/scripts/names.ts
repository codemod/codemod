import type { SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";

export type Node = SgNode<Python>;

/** Where a requests name goes in httpx. `module` is the module the new name lives in. */
export interface Target {
  module: "httpx" | "json";
  name: string;
}

const httpx = (name: string): Target => ({ module: "httpx", name });

export const FUNCTIONS = new Set([
  "get",
  "post",
  "put",
  "patch",
  "delete",
  "head",
  "options",
  "request",
]);

// Every requests name the codemod knows how to replace, keyed by the name requests documents.
export const TARGETS: Record<string, Target> = {
  ...Object.fromEntries([...FUNCTIONS].map((f) => [`requests.${f}`, httpx(f)])),
  // Not a requests name: the migration writes `requests.stream(...)` for streamed calls
  // and the import pass turns it into httpx.stream.
  "requests.stream": httpx("stream"),
  "requests.Session": httpx("Client"),
  "requests.session": httpx("Client"),
  "requests.Response": httpx("Response"),
  "requests.codes": httpx("codes"),
  "requests.auth.HTTPBasicAuth": httpx("BasicAuth"),
  "requests.auth.HTTPDigestAuth": httpx("DigestAuth"),
  // Exceptions. requests raises HTTPError from raise_for_status(); httpx calls that
  // HTTPStatusError and uses HTTPError for the base class.
  "requests.RequestException": httpx("HTTPError"),
  "requests.HTTPError": httpx("HTTPStatusError"),
  "requests.ConnectionError": httpx("NetworkError"),
  "requests.Timeout": httpx("TimeoutException"),
  "requests.ConnectTimeout": httpx("ConnectTimeout"),
  "requests.ReadTimeout": httpx("ReadTimeout"),
  "requests.TooManyRedirects": httpx("TooManyRedirects"),
  "requests.InvalidURL": httpx("InvalidURL"),
  "requests.MissingSchema": httpx("UnsupportedProtocol"),
  "requests.InvalidSchema": httpx("UnsupportedProtocol"),
  "requests.ProxyError": httpx("ProxyError"),
  "requests.SSLError": httpx("ConnectError"),
  "requests.ChunkedEncodingError": httpx("RemoteProtocolError"),
  "requests.ContentDecodingError": httpx("DecodingError"),
  "requests.StreamConsumedError": httpx("StreamConsumed"),
  // httpx's Response.json() raises the standard library's error.
  "requests.JSONDecodeError": { module: "json", name: "JSONDecodeError" },
};

export const EXCEPTIONS = new Set(
  Object.keys(TARGETS).filter((k) => /Error$|Exception$|Timeout$|Redirects$|URL$|Schema$/.test(k)),
);

// httpx.codes has these names, in upper case and in lower case.
export const HTTPX_CODES = new Set(
  "CONTINUE SWITCHING_PROTOCOLS PROCESSING EARLY_HINTS OK CREATED ACCEPTED NON_AUTHORITATIVE_INFORMATION NO_CONTENT RESET_CONTENT PARTIAL_CONTENT MULTI_STATUS ALREADY_REPORTED IM_USED MULTIPLE_CHOICES MOVED_PERMANENTLY FOUND SEE_OTHER NOT_MODIFIED USE_PROXY TEMPORARY_REDIRECT PERMANENT_REDIRECT BAD_REQUEST UNAUTHORIZED PAYMENT_REQUIRED FORBIDDEN NOT_FOUND METHOD_NOT_ALLOWED NOT_ACCEPTABLE PROXY_AUTHENTICATION_REQUIRED REQUEST_TIMEOUT CONFLICT GONE LENGTH_REQUIRED PRECONDITION_FAILED REQUEST_ENTITY_TOO_LARGE REQUEST_URI_TOO_LONG UNSUPPORTED_MEDIA_TYPE REQUESTED_RANGE_NOT_SATISFIABLE EXPECTATION_FAILED IM_A_TEAPOT MISDIRECTED_REQUEST UNPROCESSABLE_ENTITY LOCKED FAILED_DEPENDENCY TOO_EARLY UPGRADE_REQUIRED PRECONDITION_REQUIRED TOO_MANY_REQUESTS REQUEST_HEADER_FIELDS_TOO_LARGE UNAVAILABLE_FOR_LEGAL_REASONS INTERNAL_SERVER_ERROR NOT_IMPLEMENTED BAD_GATEWAY SERVICE_UNAVAILABLE GATEWAY_TIMEOUT HTTP_VERSION_NOT_SUPPORTED VARIANT_ALSO_NEGOTIATES INSUFFICIENT_STORAGE LOOP_DETECTED NOT_EXTENDED NETWORK_AUTHENTICATION_REQUIRED".split(
    " ",
  ),
);

/** requests re-exports most names from its submodules; use the short name. */
export function normalize(path: string): string {
  return path
    .replace(/^requests\.(exceptions|api|sessions|models|status_codes)\./, "requests.")
    .replace(/^requests\.compat\.JSONDecodeError$/, "requests.JSONDecodeError");
}

export interface RequestsNames {
  /** Local name -> requests path, for `from requests[.x] import y [as z]`. */
  local: Map<string, string>;
  /** Local names bound to requests or one of its modules: `import requests`, `from requests import exceptions`. */
  modules: Map<string, string>;
  /** import statements that mention requests. */
  statements: Node[];
}

const SUBMODULES = new Set([
  "exceptions",
  "auth",
  "api",
  "sessions",
  "models",
  "status_codes",
  "adapters",
  "utils",
  "structures",
  "cookies",
  "compat",
  "packages",
  "hooks",
]);

export function requestsNames(root: Node): RequestsNames {
  const names: RequestsNames = { local: new Map(), modules: new Map(), statements: [] };
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    const moduleNode = statement.field("module_name");
    const module = moduleNode?.text() ?? "";
    if (module !== "requests" && !module.startsWith("requests.")) continue;
    names.statements.push(statement);
    for (const imported of statement.children()) {
      if (imported.range().start.index === moduleNode?.range().start.index) continue;
      let name: string | undefined;
      let alias: string | undefined;
      if (imported.kind() === "dotted_name") name = imported.text();
      else if (imported.kind() === "aliased_import") {
        name = imported.field("name")?.text();
        alias = imported.field("alias")?.text();
      } else if (imported.kind() === "wildcard_import") names.local.set("*", `${module}.*`);
      if (!name) continue;
      const path = `${module}.${name}`;
      if (module === "requests" && SUBMODULES.has(name)) names.modules.set(alias ?? name, path);
      else names.local.set(alias ?? name, path);
    }
  }
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    let mentions = false;
    for (const imported of statement.children()) {
      const dotted =
        imported.kind() === "aliased_import"
          ? imported.field("name")?.text()
          : imported.kind() === "dotted_name"
            ? imported.text()
            : undefined;
      if (!dotted || (dotted !== "requests" && !dotted.startsWith("requests."))) continue;
      mentions = true;
      const alias =
        imported.kind() === "aliased_import" ? imported.field("alias")?.text() : undefined;
      // `import requests.exceptions` binds `requests`.
      if (alias) names.modules.set(alias, dotted);
      else names.modules.set("requests", "requests");
    }
    if (mentions) names.statements.push(statement);
  }
  return names;
}

/** The requests path a name or attribute chain refers to, if it is one. */
export function requestsPath(
  node: Node | null | undefined,
  names: RequestsNames,
): string | undefined {
  if (!node) return undefined;
  if (node.kind() === "identifier") {
    const text = node.text();
    return names.local.get(text) ?? names.modules.get(text);
  }
  if (node.kind() === "attribute") {
    const base = requestsPath(node.field("object"), names);
    const attribute = node.field("attribute")?.text();
    if (base && attribute) return `${base}.${attribute}`;
  }
  return undefined;
}

/** True when `node` is a bare identifier being used as a name, not a definition, keyword or attribute. */
export function isReference(node: Node): boolean {
  const parent = node.parent();
  if (!parent) return false;
  const kind = parent.kind();
  if (
    kind === "attribute" &&
    parent.field("attribute")?.range().start.index === node.range().start.index
  )
    return false;
  if (
    kind === "keyword_argument" &&
    parent.field("name")?.range().start.index === node.range().start.index
  )
    return false;
  if (
    (kind === "function_definition" || kind === "class_definition") &&
    parent.field("name")?.range().start.index === node.range().start.index
  )
    return false;
  if (kind === "dotted_name" || kind === "aliased_import") return false;
  return true;
}

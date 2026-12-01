// Requests from the report UI to the local report server that serves it.
//
// Each report server has its own access token. The CLI opens the page with
// the token in the URL fragment (#token=...), which the browser never sends
// to a server or puts in a referrer. It is read once, kept in this tab's
// session storage so a reload still works, and removed from the address bar.

const TOKEN_HEADER = "X-Codemod-Report-Token";
const TOKEN_STORAGE_KEY = "codemod-report-token";

function takeReportToken(): string | null {
  const fromFragment = new URLSearchParams(window.location.hash.slice(1)).get("token");
  if (fromFragment) {
    try {
      window.sessionStorage.setItem(TOKEN_STORAGE_KEY, fromFragment);
    } catch {
      // Without storage the token lasts until the page is reloaded.
    }
    window.history.replaceState(
      window.history.state,
      "",
      window.location.pathname + window.location.search,
    );
    return fromFragment;
  }
  try {
    return window.sessionStorage.getItem(TOKEN_STORAGE_KEY);
  } catch {
    return null;
  }
}

const reportToken = takeReportToken();

export const MISSING_TOKEN_MESSAGE =
  "This report needs the link the codemod CLI opened. Run the codemod again to get a new one.";

/** GET a report server API route. */
export function apiGet(path: string): Promise<Response> {
  return fetch(path, {
    headers: reportToken ? { [TOKEN_HEADER]: reportToken } : {},
    credentials: "omit",
    cache: "no-store",
  });
}

/** POST JSON to a report server API route. */
export function apiPost(path: string, body: unknown = {}): Promise<Response> {
  return fetch(path, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      ...(reportToken ? { [TOKEN_HEADER]: reportToken } : {}),
    },
    body: JSON.stringify(body),
    credentials: "omit",
    cache: "no-store",
  });
}

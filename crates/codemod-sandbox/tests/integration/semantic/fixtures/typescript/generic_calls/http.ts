export async function post<T>(url: string, body: unknown): Promise<T> {
  return (await fetch(url, { method: "POST", body: JSON.stringify(body) })).json();
}

export async function get<T>(url: string): Promise<T> {
  return (await fetch(url)).json();
}

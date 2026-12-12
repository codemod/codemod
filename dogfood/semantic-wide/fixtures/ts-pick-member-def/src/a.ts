export interface Api<T> {
  get: () => T
  set: (v: T) => void
}
type ReadApi<T> = Pick<Api<T>, 'get'>

export function viaAlias(api: ReadApi<number>) {
  return api.get()
}
export function viaPick(api: Pick<Api<number>, 'get'>) {
  return api.get()
}
export function viaInterface(api: Api<number>) {
  return api.get()
}

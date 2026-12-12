export function f(g: (cb: () => void) => void) {
  let cur: symbol
  g(() => {
    cur = Symbol()
  })
  return () => cur
}

export function h() {
  let n = 0
  const inc = () => {
    n = n + 1
  }
  inc()
  return n
}

export function k(flag: boolean) {
  let v: number
  if (flag) {
    v = 1
  } else {
    v = 2
  }
  return v
}

const u = {};
u.esc = function (s) { return s + '!'; };
function named(x) { return x; }
u.named = named;
export function local() { return u.esc('a') + u.named('b'); }
export function local2() { const r = u.esc('c'); return r; }
export default u;

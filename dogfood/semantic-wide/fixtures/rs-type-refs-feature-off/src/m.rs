use crate::S;

pub struct K {
    s: S,
}

pub fn mk(n: u8) -> K {
    K { s: S::A(n) }
}

pub fn val(k: &K) -> u8 {
    k.s.get()
}

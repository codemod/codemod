pub struct K(u8);

impl K {
    pub fn mk(x: u8) -> K {
        K(x)
    }
}

pub fn plain() -> u8 {
    K::mk(1).0
}

pub fn in_assert_eq() {
    assert_eq!(1, K::mk(2).0);
}

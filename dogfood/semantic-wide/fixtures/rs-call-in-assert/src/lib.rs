pub struct K(u8);

impl K {
    pub fn mk(x: u8) -> K {
        K(x)
    }
    pub fn v(&self) -> u8 {
        self.0
    }
}

pub fn plain() -> u8 {
    K::mk(1).v()
}

pub fn in_assert_eq() {
    assert_eq!(1, K::mk(2).v());
}

pub fn in_assert() {
    assert!(K::mk(3).v() == 3);
}

pub fn in_format() -> String {
    format!("{}", K::mk(4).v())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t() {
        assert_eq!(5, K::mk(5).v());
        let k = K::mk(6);
        assert!(k.v() == 6);
    }
}

pub struct K<'k>(&'k str);

impl<'k> K<'k> {
    pub fn from_str(x: &'k str) -> Self {
        K(x)
    }
    pub fn v(&self) -> &str {
        self.0
    }
}

pub fn plain() -> usize {
    K::from_str("a").v().len()
}

pub fn in_assert_eq() {
    assert_eq!("b", K::from_str("b").v());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t() {
        assert_eq!("c", K::from_str("c").v());
        let k = K::from_str("d");
        assert!(k.v() == "d");
    }
}

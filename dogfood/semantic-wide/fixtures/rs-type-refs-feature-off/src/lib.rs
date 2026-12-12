#[derive(Clone, Copy)]
enum S {
    A(u8),
}

impl S {
    fn get(&self) -> u8 {
        match *self {
            S::A(n) => n,
        }
    }
}

#[cfg(feature = "x")]
pub mod m;

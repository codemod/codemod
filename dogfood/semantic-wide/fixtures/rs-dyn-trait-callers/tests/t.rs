use dynt::{by_ref, Pre};

struct T;

impl Pre for T {
    fn run(&self, n: u32) -> u32 {
        n + 3
    }
}

#[test]
fn t() {
    by_ref(&T);
}

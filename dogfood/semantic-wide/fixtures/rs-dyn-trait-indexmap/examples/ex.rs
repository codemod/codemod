use dynt::{Pre, A};

fn handle(pre: &dyn Pre) -> u32 {
    pre.run(5)
}

fn main() {
    handle(&A);
}

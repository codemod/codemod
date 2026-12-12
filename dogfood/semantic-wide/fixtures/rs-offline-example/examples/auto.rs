use offline_example::parse;

fn helper(i: &str) -> usize {
    let n = parse(i);
    n + 1
}

fn main() {
    let _ = helper("x");
}

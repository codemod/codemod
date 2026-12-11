gen::include_hidden!();

pub trait Greet {
    fn greet() -> &'static str {
        "hi"
    }
}

#[derive(gen::Greet)]
struct Cli;

pub fn helper() -> u32 {
    1
}

fn main() {
    let _ = Cli::greet();
    let _ = helper();
}

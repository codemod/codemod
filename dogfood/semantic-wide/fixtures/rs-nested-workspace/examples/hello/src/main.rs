fn route(_f: fn()) {}

fn handler() {}

fn main() {
    route(handler);
}

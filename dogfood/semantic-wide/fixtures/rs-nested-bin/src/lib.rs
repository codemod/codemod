pub fn route(_f: fn()) {}

fn handler() {}

pub fn app() {
    route(handler);
}

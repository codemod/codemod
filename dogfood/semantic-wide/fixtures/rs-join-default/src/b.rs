use crate::get;

fn handler() -> u32 {
    2
}

pub fn route_b() -> u32 {
    get(handler)
}

pub fn nested_b() -> u32 {
    fn inner() -> u32 {
        20
    }
    get(inner)
}

pub fn nested_in_closure_b() -> u32 {
    fn deep() -> u32 {
        21
    }
    let run = move || get(deep);
    run()
}

use crate::get;

fn handler() -> u32 {
    1
}

pub fn route_a() -> u32 {
    get(handler)
}

pub fn nested_a() -> u32 {
    fn inner() -> u32 {
        10
    }
    get(inner)
}

pub fn nested_in_closure_a() -> u32 {
    fn deep() -> u32 {
        11
    }
    let run = move || get(deep);
    run()
}

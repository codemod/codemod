include!(concat!(env!("OUT_DIR"), "/gen.rs"));

pub fn helper() -> u32 {
    1
}

pub fn direct() -> u32 {
    helper()
}

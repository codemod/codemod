mod a;
mod b;
#[cfg(feature = "extra")]
mod gated;

pub fn get(f: fn() -> u32) -> u32 {
    f()
}

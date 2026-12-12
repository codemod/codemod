pub fn straight() -> u32 {
    let mut x = 1;
    x = 2;
    x
}
pub fn aug(a: u32) -> u32 {
    let mut y = 0;
    y += a;
    y
}
pub fn loop_aug(v: &[u32]) -> u32 {
    let mut z = 0;
    for n in v {
        z += n;
    }
    z
}

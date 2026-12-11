pub fn pick(flag: bool) -> Option<u32> {
    let mut out: Option<u32> = None;
    if flag {
        out = Some(7);
    }
    out
}

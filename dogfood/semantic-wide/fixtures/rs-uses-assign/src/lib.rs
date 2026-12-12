pub fn first(v: &[u32]) -> bool {
    let mut seen = false;
    for n in v {
        if !seen {
            seen = true;
        }
        if *n > 3 {
            return seen;
        }
    }
    seen
}

pub fn hello() -> u32 {
    1
}
#[cfg(test)]
mod tests {
    #[test]
    fn u() {
        b::helper();
    }
}

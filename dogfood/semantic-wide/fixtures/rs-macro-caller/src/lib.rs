pub fn parse(x: &str) -> usize {
    x.len()
}

macro_rules! target {
    (|$x:ident: $t:ty| $body:expr) => {
        #[no_mangle]
        pub extern "C" fn run_target(data: *const u8, len: usize) {
            let $x: $t = unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(data, len)) };
            $body;
        }
    };
}

target!(|s: &str| parse(s));

pub fn direct() -> usize {
    parse("a")
}

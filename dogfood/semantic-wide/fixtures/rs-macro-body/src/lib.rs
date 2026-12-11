fn helper() -> u32 {
    1
}

macro_rules! call_helper {
    () => {
        helper()
    };
}

pub fn via_macro() -> u32 {
    call_helper!()
}

pub fn direct() -> u32 {
    helper()
}

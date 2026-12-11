macro_rules! wrap {
    ($($item:item)*) => { $($item)* };
}

wrap! {
    pub fn inside() -> u32 {
        helper()
    }
}

pub fn helper() -> u32 {
    1
}

pub fn outside() -> u32 {
    inside()
}

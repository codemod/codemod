macro_rules! wrap {
    ($($t:tt)*) => { $($t)* };
}

wrap! {
    pub struct M { x: u32 }
}

impl M {
    fn target(&self) -> u32 { self.x }
    fn caller(&self) -> u32 { self.target() }
}

pub struct P { x: u32 }

impl P {
    fn target(&self) -> u32 { self.x }
    fn caller(&self) -> u32 { self.target() }
}

pub fn outside(m: &M, p: &P) -> u32 {
    m.target() + p.target()
}

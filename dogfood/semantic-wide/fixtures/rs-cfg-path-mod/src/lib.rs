#[cfg(feature = "fast")]
#[path = "imp_fast.rs"]
mod imp;

#[cfg(not(feature = "fast"))]
#[path = "imp_slow.rs"]
mod imp;

pub struct Cell(imp::Inner);

impl Cell {
    pub fn new() -> Self {
        Cell(imp::Inner::new())
    }

    pub fn run(&self) -> u32 {
        self.0.step()
    }
}

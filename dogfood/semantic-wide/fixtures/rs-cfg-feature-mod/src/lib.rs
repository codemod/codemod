pub struct Bag { n: u32 }
impl Bag {
    pub fn add(&mut self, v: u32) -> u32 { self.n += v; self.n }
}
#[cfg(feature = "alloc")]
mod gated;
mod open;

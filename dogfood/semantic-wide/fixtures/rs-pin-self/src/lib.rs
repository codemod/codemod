use std::pin::Pin;

pub struct L { x: u32 }

impl L {
    fn target(self: Pin<&mut Self>) -> u32 { self.x }
    fn plain(&mut self) -> u32 { self.x }
    fn a(mut self: Pin<&mut Self>) -> u32 { self.as_mut().target() }
    fn b(mut self: Pin<&mut Self>) -> u32 { let this = self.as_mut(); this.target() }
    fn c(self: Pin<&mut Self>) -> u32 { self.target() }
    fn d(&mut self) -> u32 { self.plain() }
}

pub fn e(l: Pin<&mut L>) -> u32 { l.target() }

pub struct G<T, B> { t: T, b: B }

impl<T, B: Unpin> G<T, B> {
    fn gtarget(self: Pin<&mut Self>) -> u32 { 1 }
    fn ga(self: Pin<&mut Self>) -> u32 { self.gtarget() }
    fn gplain(&mut self) -> u32 { 2 }
    fn gb(&mut self) -> u32 { self.gplain() }
}

pub fn run(l: &mut L) -> u32 {
    let p = Pin::new(l);
    p.c()
}

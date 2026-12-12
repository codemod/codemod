pub struct Inner { n: u32 }
impl Inner {
    pub fn try_add(&mut self, v: u32) -> Option<u32> { self.n += v; None }
}
pub enum Outer { Heap(Vec<u32>), Inline(Inner) }
impl Outer {
    pub fn add(&mut self, v: u32) {
        let arr = match self {
            Outer::Heap(h) => return h.push(v),
            Outer::Inline(a) => a,
        };
        if let Some(x) = arr.try_add(v) { let _ = x; }
    }
    pub fn add2(&mut self, v: u32) {
        match self {
            Outer::Heap(h) => h.push(v),
            Outer::Inline(a) => { if let Some(x) = a.try_add(v) { let _ = x; } }
        }
    }
    pub fn add3(&mut self, v: u32) {
        let arr = match self { Outer::Heap(_) => return, Outer::Inline(a) => a };
        let r = arr.try_add(v);
        let _ = r;
    }
}
pub fn plain(i: &mut Inner) -> Option<u32> {
    let j = i;
    j.try_add(1)
}
pub fn plain2(i: &mut Inner) {
    let j = i;
    if let Some(x) = j.try_add(1) { let _ = x; }
}
pub struct Wrap<T> { o: Outer, t: T }
impl<T> Wrap<T> {
    pub fn nested(&mut self, v: u32) {
        fn helper(i: &mut Inner, v: u32) -> u32 { i.n + v }
        match &mut self.o {
            Outer::Heap(h) => h.push(v),
            Outer::Inline(a) => { if let Some(x) = a.try_add(v) { let _ = helper(a, x); } }
        }
    }
    pub fn asserted(&mut self, v: u32) {
        assert!(v <= 10, "v (is {}) should be <= 10", v);
        let arr = match &mut self.o {
            Outer::Heap(h) => return h.push(v),
            Outer::Inline(a) => a,
        };
        if let Some(x) = arr.try_add(v) { let _ = x; }
    }
    pub fn asserted_plain(&mut self, v: u32) {
        let arr = match &mut self.o {
            Outer::Heap(h) => return h.push(v),
            Outer::Inline(a) => a,
        };
        if let Some(x) = arr.try_add(v) { let _ = x; }
    }
}

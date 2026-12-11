use std::collections::HashMap;

pub trait Pre {
    fn run(&self, n: u32) -> u32;
}

pub struct A;

impl Pre for A {
    fn run(&self, n: u32) -> u32 {
        n + 1
    }
}

pub fn by_ref(p: &dyn Pre) -> u32 {
    p.run(1)
}

pub fn by_vec(ps: &Vec<Box<dyn Pre>>) -> u32 {
    let mut n = 0;
    for p in ps.iter() {
        n = p.run(n);
    }
    n
}

pub fn by_map(ps: &HashMap<String, Box<dyn Pre>>) -> u32 {
    let mut n = 0;
    for p in ps.values() {
        n = p.run(n);
    }
    n
}

pub struct Holder {
    pres: HashMap<String, Box<dyn Pre>>,
}

impl Holder {
    pub fn go(&self) -> u32 {
        let mut n = 0;
        for p in self.pres.values() {
            n = p.run(n);
        }
        n
    }
}

pub fn local_impl() -> u32 {
    struct L;
    impl Pre for L {
        fn run(&self, n: u32) -> u32 {
            n + 2
        }
    }
    by_ref(&L)
}

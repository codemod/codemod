pub unsafe trait Key: Copy + Clone {
    fn data(&self) -> u32;
}

pub trait Plain: Copy {
    fn data2(&self) -> u32;
}

pub struct Map<K> {
    k: Option<K>,
}

impl<K: Key> Map<K> {
    pub fn remove(&mut self, key: K) -> u32 {
        key.data()
    }
}

impl<K: Plain> Map<K> {
    pub fn remove2(&mut self, key: K) -> u32 {
        key.data2()
    }
}

pub fn free<K: Key>(key: K) -> u32 {
    key.data()
}

#[derive(Clone, Copy)]
pub struct A;
unsafe impl Key for A {
    fn data(&self) -> u32 {
        1
    }
}

macro_rules! make_key {
    ($name:ident) => {
        #[derive(Clone, Copy)]
        pub struct $name;
        impl Plain for $name {
            fn data2(&self) -> u32 {
                2
            }
        }
    };
}

make_key!(B);

pub(crate) struct Inner(u32);

impl Inner {
    pub(crate) fn new() -> Self {
        Inner(0)
    }

    pub(crate) fn step(&self) -> u32 {
        self.0 + 1
    }
}

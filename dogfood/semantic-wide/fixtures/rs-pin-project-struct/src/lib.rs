use std::borrow::Borrow;
use std::pin::Pin;

pub struct Inner<T> { t: T }

pin_project_lite::pin_project! {
    pub struct M {
        x: u32,
    }
}

impl M {
    fn target(self: Pin<&mut Self>) -> u32 { 1 }
    fn caller(mut self: Pin<&mut Self>) -> u32 { self.as_mut().target() }
    fn plain(&self) -> u32 { self.x }
    fn caller2(&self) -> u32 { self.plain() }
}

pin_project_lite::pin_project! {
    pub struct G<T, B: Borrow<Inner<T>>>
    where
        B: Unpin,
    {
        event: B,
        #[pin]
        x: Option<T>,
    }
}

pin_project_lite::pin_project! {
    struct D<T, B: Borrow<Inner<T>>>
    where
        B: Unpin,
    {
        event: B,
        #[pin]
        x: Option<T>,
    }

    impl<T, B: Borrow<Inner<T>>> PinnedDrop for D<T, B>
    where
        B: Unpin,
    {
        fn drop(this: Pin<&mut Self>) {
            let _ = this.project();
        }
    }
}

impl<T, B: Borrow<Inner<T>> + Unpin> D<T, B> {
    fn target(self: Pin<&mut Self>) -> u32 { 6 }
    fn caller(mut self: Pin<&mut Self>) -> u32 { self.as_mut().target() }
    fn plain(&self) -> u32 { 7 }
    fn caller2(&self) -> u32 { self.plain() }
}

impl<T, B: Borrow<Inner<T>> + Unpin> G<T, B> {
    fn target(self: Pin<&mut Self>) -> u32 { 2 }
    fn caller(mut self: Pin<&mut Self>) -> u32 { self.as_mut().target() }
    fn plain(&self) -> u32 { 3 }
    fn caller2(&self) -> u32 { self.plain() }
}

pub struct H<T, B: Borrow<Inner<T>>>
where
    B: Unpin,
{
    event: B,
    x: Option<T>,
}

impl<T, B: Borrow<Inner<T>> + Unpin> H<T, B> {
    fn target(self: Pin<&mut Self>) -> u32 { 4 }
    fn caller(mut self: Pin<&mut Self>) -> u32 { self.as_mut().target() }
    fn plain(&self) -> u32 { 5 }
    fn caller2(&self) -> u32 { self.plain() }
}

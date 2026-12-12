use std::pin::Pin;

pub struct P { x: u32 }

impl P {
    fn t1(self: Pin<&mut Self>) -> u32 { 1 }
    fn t2(self: Pin<&mut Self>) -> u32 { 2 }
    fn t3(self: Pin<&mut Self>) -> u32 { 3 }
    fn t4(self: Pin<&mut Self>) -> u32 { 4 }

    fn full(mut self: Pin<&mut Self>) -> u32 {
        fn helper() -> u32 { 1 }
        thread_local! { static K: u32 = helper(); }
        K.try_with({
            let this = self.as_mut();
            |k| this.t1()
        })
        .unwrap_or_else(|_| self.as_mut().t2())
    }

    fn no_tls(mut self: Pin<&mut Self>) -> u32 {
        Some(1)
            .map({
                let this = self.as_mut();
                |k| this.t3()
            })
            .unwrap_or_else(|| 0)
    }

    fn closure_only(mut self: Pin<&mut Self>) -> u32 {
        let f = |k: u32| self.as_mut().t4();
        f(1)
    }
}

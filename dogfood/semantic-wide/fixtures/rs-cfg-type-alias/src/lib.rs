pub struct Send_;
pub struct NoSend;
impl Send_ { pub fn new() -> Self { Send_ } }
impl NoSend { pub fn new() -> Self { NoSend } }
#[cfg(feature = "send")]
type Marker = Send_;
#[cfg(not(feature = "send"))]
type Marker = NoSend;

pub fn make() -> Marker {
    Marker::new()
}

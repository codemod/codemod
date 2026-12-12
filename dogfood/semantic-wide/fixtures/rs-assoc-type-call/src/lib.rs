pub trait Hex: Sized {
    fn parse_hex(s: &str) -> Option<Self>;
}
pub trait Fl {
    type Bits;
    fn empty() -> Self;
}
pub fn angle<B: Fl>(s: &str) -> Option<B::Bits>
where
    B::Bits: Hex,
{
    let _e = B::empty();
    <B::Bits>::parse_hex(s)
}
pub fn plain<B: Fl>(s: &str) -> Option<B::Bits>
where
    B::Bits: Hex,
{
    B::Bits::parse_hex(s)
}
pub fn generic<H: Hex>(s: &str) -> Option<H> {
    <H>::parse_hex(s)
}

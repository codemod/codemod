macro_rules! cfg_a {
    ($($item:item)*) => { $( #[cfg(feature = "a")] $item )* }
}
pub mod err;
cfg_a! { mod gated; }
#[cfg(feature = "a")]
mod gated2;

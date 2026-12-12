#[cfg(feature = "a")]
mod gated;
mod plain;

pub fn top() -> u32 {
    plain::p() + gated_call()
}

#[cfg(feature = "a")]
fn gated_call() -> u32 { gated::g() }

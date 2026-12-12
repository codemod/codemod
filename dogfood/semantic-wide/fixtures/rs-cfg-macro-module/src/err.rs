pub struct E;
impl E {
    pub(crate) fn new_x() -> E { E }
    fn new_user() -> E { E }
    #[cfg(feature = "a")]
    pub(crate) fn new_user_header() -> E { Self::new_user() }
    pub(crate) fn new_user_plain() -> E { Self::new_user() }
}

pub struct Config;
impl Config {
    #[cfg(feature = "std")]
    pub fn builder() -> Config { Config }
    pub fn plain() -> Config { Config }
}

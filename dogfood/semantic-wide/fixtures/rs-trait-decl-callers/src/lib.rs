pub trait Pay {
    fn pay(&self) -> u32;
}

pub struct Card;

impl Pay for Card {
    fn pay(&self) -> u32 {
        1
    }
}

pub fn charge<P: Pay>(p: &P) -> u32 {
    p.pay()
}

pub fn charge_dyn(p: &dyn Pay) -> u32 {
    p.pay()
}

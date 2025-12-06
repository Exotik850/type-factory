/// The current time of the world
pub struct Time(u128);

impl Default for Time {
    fn default() -> Self {
        Self(0)
    }
}

impl Time {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn advance(&mut self) {
        self.advance_by(1);
    }

    pub fn advance_by(&mut self, delta: u128) {
        self.0 = self.0.saturating_add(delta);
    }

    pub fn advance_until<F>(&mut self, mut f: F)
    where
        F: FnMut(&Self) -> bool,
    {
        while !f(self) {
            self.advance();
        }
    }

    pub fn advance_until_max<F>(&mut self, max: u128, mut f: F)
    where
        F: FnMut(&Self) -> bool,
    {
        let target = self.0.saturating_add(max);
        while !f(self) && self.0 < target {
            self.advance();
        }
    }

    pub fn now(&self) -> u128 {
        self.0
    }
}

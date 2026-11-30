#[derive(Clone, Copy, Default)]
pub(crate) struct PairMoments {
    pub(crate) count: u32,
    pub(crate) mean_x: f64,
    mean_y: f64,
    pub(crate) square_x: f64,
    square_y: f64,
    pub(crate) cross: f64,
}

impl PairMoments {
    pub(crate) fn sample(x: f64, y: f64) -> Self {
        Self {
            count: 1,
            mean_x: x,
            mean_y: y,
            ..Self::default()
        }
    }

    pub(crate) fn merge(self, next: Self) -> Self {
        if self.count == 0 {
            return next;
        }
        if next.count == 0 {
            return self;
        }
        let count = self.count + next.count;
        let share = f64::from(next.count) / f64::from(count);
        let weight = f64::from(self.count) * share;
        let dx = next.mean_x - self.mean_x;
        let dy = next.mean_y - self.mean_y;
        Self {
            count,
            mean_x: self.mean_x + dx * share,
            mean_y: self.mean_y + dy * share,
            square_x: self.square_x + next.square_x + weight * dx * dx,
            square_y: self.square_y + next.square_y + weight * dy * dy,
            cross: self.cross + next.cross + weight * dx * dy,
        }
    }

    pub(crate) fn volatility(self, scale: f64) -> Option<f64> {
        (self.count >= 2).then(|| (self.square_x / f64::from(self.count - 1)).sqrt() * scale)
    }

    pub(crate) fn correlation(self) -> Option<f64> {
        (self.count >= 2 && self.square_x > 0.0 && self.square_y > 0.0)
            .then(|| (self.cross / (self.square_x.sqrt() * self.square_y.sqrt())).clamp(-1.0, 1.0))
    }
}

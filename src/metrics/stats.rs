#[derive(Default, Debug)]
pub struct Stats {
    pub min: f64,
    pub max: f64,
    pub count: f64,
    pub sum: f64,
    pub mean: f64,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            min: 0.0,
            max: 0.0,
            count: 0.0,
            sum: 0.0,
            mean: 0.0,
        }
    }

    pub fn update(&mut self, weather: f64) {
        self.min = self.min.min(weather);
        self.max = self.max.max(weather);
        self.count += 1.0;
        self.sum += weather;
        self.mean = self.sum / self.count;
    }
}

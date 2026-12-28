#[derive(Debug)]
pub struct Stats {
    pub min: f64,
    pub max: f64,
    pub count: usize,
    pub sum: f64,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            min: f64::MAX,
            max: f64::MIN,
            count: 0,
            sum: 0.0,
        }
    }
}

impl Stats {
    pub fn new() -> Self {
        Self {
            min: f64::MAX,
            max: f64::MIN,
            count: 0,
            sum: 0.0,
        }
    }

    pub fn update(&mut self, weather: f64) {
        self.min = self.min.min(weather);
        self.max = self.max.max(weather);
        self.count += 1;
        self.sum += weather;
    }

    pub fn mean(&self) -> f64 {
        self.sum / self.count as f64
    }
}

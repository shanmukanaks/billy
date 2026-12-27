use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

use billy::metrics::stats::Stats;

fn main() {
    let f = File::open("measurements.txt").unwrap();
    let mut f = BufReader::new(f);
    let mut stats: HashMap<String, Stats> = HashMap::new();

    for line in f.lines() {
        let l = line.unwrap();
        let (station, weather) = l.split_once(";").unwrap();
        let weather: f64 = weather.parse().unwrap();

        stats
            .entry(station.to_string())
            .or_default()
            .update(weather);
    }
    // println!("{:?}", stats.iter().take(5));
}

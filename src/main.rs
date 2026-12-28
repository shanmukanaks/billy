use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader},
};

use billy::metrics::stats::Stats;

fn main() {
    let f = File::open("measurements.txt").unwrap();
    let mut f = BufReader::new(f);
    let mut stats: BTreeMap<String, Stats> = BTreeMap::new();

    for line in f.lines() {
        let l = line.unwrap();
        let (station, weather) = l.split_once(";").unwrap();
        let weather: f64 = weather.parse().unwrap();

        stats
            .entry(station.to_string())
            .or_default()
            .update(weather);
    }
    print!("{{");
    let mut stats_peak = stats.into_iter().peekable();
    while let Some((station, stat)) = stats_peak.next() {
        print!(
            "{:?}={:?}/{:?}/{:?}",
            station, stat.min, stat.mean, stat.max
        );

        if stats_peak.peek().is_some() {
            print!(", ");
        }
    }
    print!("}}");
}

use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    str::from_utf8,
};

use billy::metrics::stats::Stats;

fn main() {
    let f = File::open("measurements.txt").unwrap();
    let mut f = BufReader::new(f);
    let mut stats: HashMap<Vec<u8>, Stats> = HashMap::new();

    let mut station = vec![];
    let mut weather = vec![];
    let mut toggle = true;

    while let Ok(buffer) = f.fill_buf() {
        let len = buffer.len();
        if len == 0 {
            break;
        }
        for &b in buffer {
            if !b.is_ascii() {
                continue;
            } else if b == b'\n' {
                // println!("station: {:?}", from_utf8(&station));
                // println!("weather: {:?}", from_utf8(&weather));
                // println!("-------------------------------------------------------");
                stats
                    .entry(station)
                    .or_default()
                    .update(from_utf8(&weather).unwrap().parse().unwrap());

                station = vec![];
                weather = vec![];
                toggle = true;
                continue;
            } else if b == b';' {
                toggle = false;
                continue;
            }

            if toggle {
                station.push(b);
            } else {
                weather.push(b);
            }
        }

        f.consume(len);
    }
    print!("{{");
    let mut stats_peak = stats.into_iter().peekable();
    while let Some((station, stat)) = stats_peak.next() {
        print!(
            "{}={:.1}/{:.1}/{:.1}",
            from_utf8(&station).unwrap(),
            stat.min,
            stat.mean(),
            stat.max
        );

        if stats_peak.peek().is_some() {
            print!(", ");
        }
    }
    print!("}}");
}

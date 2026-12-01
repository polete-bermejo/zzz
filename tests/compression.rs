use std::fs;

use zzz::short_in_line_compress;

#[test]
fn short_compression() {
    let raw = fs::read("/usr/local/bin/floord").unwrap();

    let shorted = short_in_line_compress(&raw);
    println!("raw len: {},\nshorted len: {}", raw.len(), shorted.len());
    let reduction = (raw.len() as f64 - shorted.len() as f64) / raw.len() as f64 * 100.0;

    println!("{:.2}% reduction", reduction);
    //println!("raw: {:?}\nshorted: {:?}", raw, shorted)
}

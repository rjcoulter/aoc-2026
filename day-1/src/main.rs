use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("input")?;
    let reader = BufReader::new(file);

    let mut v: Vec<String> = Vec::new();
    for line in reader.lines() {
        let line = line?; // Unwrap each line's io::Result
        v.push(line);
    }
    
    let mut counts = HashMap::new();
    for item in v {
        *counts.entry(item).or_insert(0) += 1;
    }

    let mut sorted_counts: Vec<_> = counts.into_iter().collect();
    sorted_counts.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    println!("{:?}", sorted_counts); 

    Ok(())
}
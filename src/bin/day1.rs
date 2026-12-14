use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::{HashMap};
use std::cmp::Reverse;

/// Reads a file containing one integer per line and returns them as a Vec<i64>.
/// Whitespace around each number (including trailing spaces) is ignored.
fn read_ids(path: &str) -> Vec<i64> {
    let file = File::open(path).expect("failed to open input file");
    let reader = BufReader::new(file);

    let mut numbers = Vec::new();
    for line in reader.lines() {
        let line = line.expect("failed to read line");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: i64 = trimmed
            .parse()
            .unwrap_or_else(|_| panic!("invalid integer on line: {}", trimmed));
        numbers.push(value);
    }

    numbers
}

fn count_ids(ids: &[i64]) -> HashMap<i64, i64> {
    let mut counts = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

fn day1(counts: &HashMap<i64, i64>) {
    println!("Day 1 ! \n");
    let mut sorted: Vec<(&i64, &i64)> = counts.iter().collect();
    sorted.sort_by_key(|&(_, &value)| Reverse(value));
    let mut prod: i64 = 1;
    for idx in 0..3 {
        println!("{}: {} => {}", idx, sorted[idx].0, sorted[idx].1);
        prod *= sorted[idx].0
    }
    println!("product: {}\n", prod);
}

fn day2(counts: &HashMap<i64, i64>) {
    println!("Day 2 ! \n");
    let mut sorted: Vec<(&i64, &i64)> = counts.iter().collect();
    sorted.sort_by_key(|&(_, &value)| value);
    let mut prod: i64 = 1;
    for idx in 0..3 {
        println!("{}: {} => {}", idx, sorted[idx].0, sorted[idx].1);
        prod *= sorted[idx].0
    }
    println!("product: {}\n", prod);
}

fn main() {
    let ids = read_ids("data/day1/id_list.dat");
    let id_counts = count_ids(&ids);
    day1(&id_counts);
    day2(&id_counts);
}


use std::fs::File;
use std::io::{BufRead, BufReader};

fn read_program(path: &str) -> Vec<char> {
    let file = File::open(path).expect("Failed to open input file");
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).expect("Failed to read line");
    line.chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

fn get_idx(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0
    }
}

fn get_sort_order(c: char) -> i64 {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _=> 0
    }
}

fn find_dist(c1: i64, c2: i64) -> i64 {
    let mut dist = c2 - c1;
    if dist <= 0 {
        dist += 6;
    }
    dist
}

fn program_dist(program: &[char]) -> i64 {
    let mut current_waypoint = get_idx('r');
    let mut total_dist: i64 = 0;
    for waypoint in program {
        let waypoint = get_idx(*waypoint);
        total_dist += find_dist(current_waypoint, waypoint);
        current_waypoint = waypoint;
    }
    total_dist
}

fn main() {
    let mut program = read_program("data/day2/program.dat");
    println!("Part 1 !\n");
    let day1_total = program_dist(&program);
    println!("Total Distance: {}\n", day1_total);
    println!("Part 2 !\n");
    program.sort_by_key(|c| get_sort_order(*c));
    let day2_total = program_dist(&program);
    println!("Total Distance: {}\n", day2_total);
}
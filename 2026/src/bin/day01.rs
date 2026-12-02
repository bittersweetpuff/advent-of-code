// Advent of Code 2026: Day 1: Dusty Shed
// https://adventofcode.com/2026/day/1

use std::{collections::HashMap, fs};

fn main() {
    // Read input of the file
    let contents = fs::read_to_string("inputs/day01.txt").expect("Can't read the input file\n");
    // Split input to lines
    let lines = contents.lines();

    // Setup a hashmap for keys (IDs) and their counts
    let mut map: HashMap<i32, i32> = HashMap::new();

    for line in lines {
        // Convert number to string
        let number: i32 = i32::from_str_radix(line, 10).unwrap();
        // And add it to map (or inctement the counter)
        *map.entry(number).or_default() += 1;
    }

    // Collect keys and values into vector (you collect the reference)
    let mut count_vec: Vec<(&i32, &i32)> = map.iter().collect();
    // Count (given a and b we compare a.1 (value of pair a) to b.1 (value of pair b)
    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    // Multiply 3 last elements of sorted array
    let part1_result = count_vec[0].0 * count_vec[1].0 * count_vec[2].0;
    // Multiply 3 last elements of sorted array
    let part2_result = count_vec[count_vec.len() - 1].0
        * count_vec[count_vec.len() - 2].0
        * count_vec[count_vec.len() - 3].0;

    println!(
        "Multiplying 3 most popular IDs together gives: {}",
        part1_result
    );

    println!(
        "Multiplying 3 least popular IDs together gives: {}",
        part2_result
    );
}

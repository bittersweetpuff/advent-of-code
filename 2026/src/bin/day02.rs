// Advent of Code 2026: Day 2: Fulminating Farmland
// https://adventofcode.com/2026/day/2

use std::collections::HashMap;
use std::fs;

// order: roygbv
fn color_to_position(color: &char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        //-1 for detecting if the move is invalid and thereforce we skip that move later on
        _ => -1,
    }
}

fn max_path(steps: &str) -> i32 {
    // A bit of a dirty solution. Since we always want to move
    // max possible moves, that would be 6 every time
    // when we still have the same color.
    //
    // Then since we know we have every color moving from
    // one to another will cause us to lose 1 step each time
    // so we subtract 5 (1 for each new color)
    (steps.len() as i32 * 6) - 5
}

fn calcualte_step(start: &char, step: &char) -> i32 {
    let start_val: i32 = color_to_position(start);
    let stop_val: i32 = color_to_position(step);
    if stop_val == -1 {
        // Return 0 if the move is invalid (doesnt increase path lenght)
        return 0;
    }
    if stop_val > start_val {
        stop_val - start_val
    } else {
        6 - (start_val - stop_val)
    }
}

fn main() {
    // Read input of the file
    let input = fs::read_to_string("inputs/day02.txt").expect("Can't read the input file\n");
    // Setup a hashmap moves and their counts
    let mut moves: HashMap<char, i32> = HashMap::new();
    // Set first step
    let mut current_position: char = 'r';
    let mut path_length: i32 = 0;

    for c in input.strip_suffix("\n").unwrap().chars() {
        path_length += calcualte_step(&current_position, &c);
        // println!(
        //     "Move to {}, making {} steps",
        //     c,
        //     calcualte_step(&current_position, &c),
        // );
        current_position = c;

        // Add move to the move map
        *moves.entry(c).or_default() += 1;
    }

    println!(
        "Program would cause the robot to move {} steps",
        path_length
    );

    println!(
        "After changing moves around program would cause the robot to move {} steps",
        max_path(input.strip_suffix("\n").unwrap())
    );
}

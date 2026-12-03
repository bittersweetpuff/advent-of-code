// Advent of Code 2026: Day 3: Foggy Forest
// https://adventofcode.com/2026/day/3
use std::fs;

fn count_squares(field: &Vec<Vec<char>>) -> i32 {
    let mut square_count: i32 = 0;
    for i in 0..field.len() - 1 {
        for j in 0..field.len() - 1 {
            if field[i][j] == '#' {
                //println!("Tree at {}, {}", i, j);
                // top left corner of square detected, now we scan for bottom left
                for search in (i + 1)..field.len() {
                    //println!("Checking {}", search);
                    if field[search][j] == '#' {
                        let square_size: usize = search - i;
                        //println!("BL Corner! at {}, {}", search, j);
                        // if found bottom left corner, just look for the top right and top right
                        if i + square_size < field.len()
                            && j + square_size < field.len()
                            && field[i][j + square_size] == '#'
                            && field[i + square_size][j + square_size] == '#'
                        {
                            println!("Square!: {},{} a = {}", i, j, square_size);
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }
    square_count
}

fn main() {
    let data = fs::read_to_string("inputs/day03.txt").expect("Can't read the input file\n");

    let forest_size: usize = data.lines().next().unwrap().len();
    let mut forest = vec![vec!['.'; forest_size]; forest_size];

    for (index, line) in data.lines().enumerate() {
        for (c_index, character) in line.chars().enumerate() {
            forest[index][c_index] = character;
        }
    }

    println!("Field contains {} squares", count_squares(&forest));
}

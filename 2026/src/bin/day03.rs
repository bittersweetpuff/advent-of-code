// Advent of Code 2026: Day 3: Foggy Forest
// https://adventofcode.com/2026/day/3
use std::fs;

fn count_squares(field: &Vec<Vec<char>>) -> i32 {
    let mut square_count: i32 = 0;
    for i in 0..field.len() - 1 {
        for j in 0..field.len() - 1 {
            if field[i][j] == '#' {
                // top left corner of square detected, now we scan for bottom left
                for search in (i + 1)..field.len() {
                    if field[search][j] == '#' {
                        let square_size: usize = search - i;
                        // if found bottom left corner, just look for the top right and top right
                        if i + square_size < field.len()
                            && j + square_size < field.len()
                            && field[i][j + square_size] == '#'
                            && field[i + square_size][j + square_size] == '#'
                        {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }
    square_count
}

fn count_squares_part_2(field: &Vec<Vec<char>>) -> i32 {
    let mut square_count: i32 = 0;
    // look for a fist tree
    for i in 0..field.len() - 1 {
        for j in 0..field.len() - 1 {
            if field[i][j] == '#' {
                // look for a second corner
                for search_i in i..field.len() {
                    for search_j in (j + 1)..field.len() {
                        if field[search_i][search_j] == '#' {
                            //println!("Second corner at {}, {}", search_i, search_j);
                            let corners = get_remaining_corners(
                                i as i32,
                                j as i32,
                                search_i as i32,
                                search_j as i32,
                            );
                            if corner_on_map(field.len() as i32, corners.0)
                                && corner_on_map(field.len() as i32, corners.1)
                            {
                                if field[corners.0.0 as usize][corners.0.1 as usize] == '#'
                                    && field[corners.1.0 as usize][corners.1.1 as usize] == '#'
                                {
                                    square_count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    square_count
}

fn get_remaining_corners(i1: i32, j1: i32, i2: i32, j2: i32) -> ((i32, i32), (i32, i32)) {
    let delta_i = i2 - i1;
    let delta_j = j2 - j1;
    let corner3: (i32, i32) = ((i1 + delta_j), (j1 - delta_i));
    let corner4: (i32, i32) = (corner3.0 + delta_i, corner3.1 + delta_j);
    (corner3, corner4)
}

fn corner_on_map(mapsize: i32, corner: (i32, i32)) -> bool {
    if corner.0 < 0 || corner.1 < 0 || corner.0 >= mapsize || corner.1 >= mapsize {
        false
    } else {
        true
    }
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

    println!(
        "Field contains {} squares on grid and {} squares regardless of rotation.",
        count_squares(&forest),
        count_squares_part_2(&forest)
    );
}

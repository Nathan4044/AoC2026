use std::fs;

use day2::{part1, part2};

fn main() {
    let input = get_input();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn get_input() -> String {
    fs::read_to_string("input.txt").unwrap().trim().to_string()
}

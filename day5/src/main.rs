use std::fs;

fn main() {
    println!("{}", day5::part1(&fs::read_to_string("input.txt").unwrap()));
}

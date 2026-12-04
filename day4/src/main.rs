use std::fs;

fn main() {
    let input = read_input("input.txt");
    println!("Part 1: {}", day4::part1(&input));
    println!("Part 2: {}", day4::part2(&input));
}

fn read_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

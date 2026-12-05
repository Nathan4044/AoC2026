use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    println!("{}", day5::part1(&input));
    println!("{}", day5::part2(&input));
}

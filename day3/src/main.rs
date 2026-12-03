use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    println!("{}", day3::part1(&input));
    println!("{}", day3::part2(&input));
}

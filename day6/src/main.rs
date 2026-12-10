use std::fs;

fn main() {
    println!("{}", day6::part1(&get_input("input.txt")));
    println!("{:?}", day6::part2(&get_input("input.txt")));
}

fn get_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

use std::fs;

fn main() {
    // println!("{}", day6::part1(&get_input("input.txt")));
    println!("{:?}", day6::part2(&get_input("input.txt")));
}

fn get_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
    // String::from("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3")
}

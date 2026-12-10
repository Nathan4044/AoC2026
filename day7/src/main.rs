use std::fs;

fn main() {
    let input = get_input("input.txt");
    let locations = day7::parse_input(&input);
    let (resolved, _) = day7::resolve_locations(locations);

    println!("{:?}", day7::part1(&resolved));
    println!("{:?}", day7::part2(&resolved));
}

fn get_input(filename: &str) -> String {
    fs::read_to_string(filename).unwrap()
}

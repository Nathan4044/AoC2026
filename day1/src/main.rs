use std::error::Error;

fn main() {
    // let numbers = read_input("example.txt").unwrap();
    let numbers = read_input("input.txt").unwrap();

    let most_common = day1::part1(&numbers);
    println!("day 1 part 1 answer is {}", most_common);

    let least_common = day1::part2(&numbers);
    println!("day 1 part 2 answer is {}", least_common);
}

pub fn read_input(filename: &str) -> Result<Vec<i32>, Box<dyn Error>> {
    Ok(std::fs::read_to_string(filename)?
        .lines()
        .map(|line| line.parse())
        .collect::<Result<Vec<i32>, _>>()?)
}

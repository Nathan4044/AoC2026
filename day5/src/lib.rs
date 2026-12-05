#[derive(Debug, PartialEq)]
enum Button {
    Append(char),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Oct,
    Bksp,
}

use std::collections::HashSet;

use Button::*;

impl Button {
    fn new(input: &str) -> Button {
        if input == "[oct]" {
            return Oct;
        }

        if input == "[bksp]" {
            return Bksp;
        }

        let input: Vec<char> = input.chars().skip(1).take_while(|c| *c != ']').collect();

        match input.len() {
            4 => Replace(input[0], input[3]),
            1 => Append(input[0]),
            2 => match input[0] {
                '*' => Multiply(digit_to_number(input[1])),
                '/' => Divide(digit_to_number(input[1])),
                _ => panic!("impossible operation"),
            },
            _ => {
                dbg!(input);
                panic!("impossible instruction")
            }
        }
    }

    fn press(&self, input: &str) -> String {
        match self {
            Append(c) => {
                if input == "0" {
                    c.to_string()
                } else {
                    format!("{input}{c}")
                }
            }
            Multiply(n) => (input.parse::<u64>().unwrap() * n).to_string(),
            Divide(n) => (input.parse::<u64>().unwrap() / n).to_string(),
            Replace(from, to) => input.replace(*from, &to.to_string()),
            Oct => format!("{:o}", input.parse::<u64>().unwrap()),
            Bksp => {
                if input.len() > 1 {
                    let chars = input.chars().collect::<Vec<char>>();
                    chars.iter().take(chars.len() - 1).collect()
                } else {
                    String::from("0")
                }
            }
        }
    }
}

pub fn part1(input: &str) -> u64 {
    build_combinations(&Vec::new(), 3, &parse_input(input))
        .iter()
        .map(|instructions| {
            instructions
                .iter()
                .fold(String::from("0"), |mut acc, inst| inst.press(&mut acc))
        })
        .map(|output| output.parse::<u64>().unwrap())
        .collect::<HashSet<u64>>()
        .iter()
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let buttons = parse_input(input);

    let mut numbers = HashSet::new();
    numbers.insert(String::from("0"));

    let mut current = vec![String::from("0")];

    loop {
        let mut new = Vec::new();

        for num in &current {
            for button in &buttons {
                let n = button.press(&num);

                if n.len() <= 4 && !numbers.contains(&n) {
                    new.push(n);
                }
            }
        }

        for num in &new {
            numbers.insert(num.clone());
        }

        if new.len() == 0 {
            break;
        }

        current = new;
    }

    numbers.iter().map(|n| n.parse::<u64>().unwrap()).sum()
}

fn build_combinations<'a>(
    current: &Vec<&'a Button>,
    length: usize,
    buttons: &'a Vec<Button>,
) -> Vec<Vec<&'a Button>> {
    let mut result = Vec::new();

    if current.len() < length {
        for button in buttons {
            let mut new = current.clone();
            new.push(button);
            result.push(new.clone());
            result.append(&mut build_combinations(&new, length, buttons));
        }
    }

    result
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split_whitespace().map(|b| Button::new(b)).collect()
}

fn digit_to_number(digit: char) -> u64 {
    match digit {
        '0' => 0,
        '1' => 1,
        '2' => 2,
        '3' => 3,
        '4' => 4,
        '5' => 5,
        '6' => 6,
        '7' => 7,
        '8' => 8,
        '9' => 9,
        _ => panic!("impossible digit"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = vec![
            Append('9'),
            Multiply(9),
            Divide(2),
            Replace('1', '9'),
            Oct,
            Bksp,
        ];

        assert_eq!(result, parse_input(input));
    }

    #[test]
    fn test_execute_instruction() {
        let instructions = vec![
            ("0", Append('9'), "9"),
            ("9", Multiply(11), "99"),
            ("99", Replace('9', '3'), "33"),
        ];

        for inst in instructions {
            assert_eq!(inst.2, inst.1.press(inst.0));
        }
    }

    #[test]
    fn test_build_combinations() {
        let buttons = vec![Bksp, Oct];

        let expected: Vec<Vec<&Button>> = vec![
            vec![&Bksp],
            vec![&Bksp, &Bksp],
            vec![&Bksp, &Oct],
            vec![&Oct],
            vec![&Oct, &Bksp],
            vec![&Oct, &Oct],
        ];

        assert_eq!(expected, build_combinations(&Vec::new(), 2, &buttons));
    }
}

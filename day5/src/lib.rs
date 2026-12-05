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
}

pub fn part1(input: &str) -> u64 {
    build_combinations(&Vec::new(), 3, &parse_input(input))
        .iter()
        .map(|instructions| {
            instructions
                .iter()
                .fold(String::from("0"), |mut acc, inst| {
                    execute_instruction(&mut acc, inst);
                    acc
                })
        })
        .map(|output| output.parse::<u64>().unwrap())
        .collect::<HashSet<u64>>()
        .iter()
        .sum()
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

fn execute_instruction(current: &mut String, inst: &Button) {
    match inst {
        Append(c) => {
            if current == "0" {
                *current = c.to_string();
            } else {
                current.push(*c);
            }
        }
        Multiply(n) => *current = (current.parse::<u64>().unwrap() * n).to_string(),
        Divide(n) => *current = (current.parse::<u64>().unwrap() / n).to_string(),
        Replace(from, to) => *current = current.replace(*from, &to.to_string()),
        Oct => *current = format!("{:o}", current.parse::<u64>().unwrap()),
        Bksp => {
            if current.len() > 1 {
                current.pop();
            } else {
                *current = "0".to_string()
            }
        }
    }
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

    fn test_execute_instruction() {
        let b = Append('9');
        let mut input = String::from("0");

        let instructions = vec![
            (Append('9'), "9"),
            (Multiply(11), "99"),
            (Replace('9', '3'), "33"),
        ];

        execute_instruction(&mut input, &b);

        for inst in instructions {
            execute_instruction(&mut input, &inst.0);
            assert_eq!(inst.1, input);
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

struct Track {
    position: i64,
}

impl Track {
    fn new() -> Track {
        Track { position: 0 }
    }

    fn to(&mut self, c: char) -> i64 {
        let new_position = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("impossible value"),
        };

        let mut distance = new_position - self.position;

        if distance < 1 {
            distance += 6;
        }

        self.position = new_position;

        distance
    }
}

pub fn part1(instructions: &str) -> i64 {
    run(instructions.chars().collect())
}

pub fn part2(instructions: &str) -> i64 {
    let chars = sort_chars(instructions);
    run(chars)
}

fn run(chars: Vec<char>) -> i64 {
    let mut track = Track::new();
    let mut distance = 0;

    for c in chars {
        distance += track.to(c);
    }

    distance
}

fn sort_chars(instructions: &str) -> Vec<char> {
    let mut chars = instructions.chars().collect::<Vec<char>>();
    chars.sort_by_key(|c| match *c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => panic!("impossible instruction"),
    });

    chars
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort_chars() {
        let input = "roygbvvbgyor";
        let expected = vec!['r', 'r', 'v', 'v', 'b', 'b', 'g', 'g', 'y', 'y', 'o', 'o'];

        assert_eq!(expected, sort_chars(input));
    }

    #[test]
    fn test_part2() {
        struct TestCase<'a> {
            input: &'a str,
            result: i64,
        }

        let tests = vec![
            TestCase {
                input: "vrvbvg",
                result: 33,
            },
            TestCase {
                input: "groovyyoyo",
                result: 55,
            },
        ];

        for test in tests {
            assert_eq!(test.result, part2(test.input));
        }
    }
}

#[derive(Debug, PartialEq)]
enum Point {
    Tree,
    Ground,
}

use Point::{Ground, Tree};

pub fn part1(input: &str) -> u64 {
    find_aligned_squares(generate_forest(input))
}

pub fn part2(input: &str) -> u64 {
    find_all_squares(generate_forest(input))
}

fn generate_forest(input: &str) -> Vec<Vec<Point>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '.' => Ground,
                    '#' => Tree,
                    _ => panic!("impossible input"),
                })
                .collect()
        })
        .collect()
}

fn find_aligned_squares(forest: Vec<Vec<Point>>) -> u64 {
    let mut count = 0;

    for (y, line) in forest.iter().enumerate() {
        let remaining_below = forest.len() - y;

        for (x, point) in line.iter().enumerate() {
            if *point == Ground {
                continue;
            }

            let remaining_right = line.len() - x;

            for i in 1..remaining_right.min(remaining_below) {
                if vec![&forest[y][x + i], &forest[y + i][x], &forest[y + i][x + i]]
                    .iter()
                    .all(|p| **p == Tree)
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn find_all_squares(forest: Vec<Vec<Point>>) -> u64 {
    let mut count = 0;
    let x_max = forest[0].len();
    let y_max = forest.len();

    for (y, line) in forest.iter().enumerate() {
        for (x, point) in line.iter().enumerate() {
            if *point == Ground {
                continue;
            }

            for n in 0..(x_max - x) {
                for m in 0..=x {
                    if y + n + m >= y_max || (n == 0 && m == 0) {
                        break;
                    }

                    if vec![
                        &forest[y + m][x + n],
                        &forest[y + n][x - m],
                        &forest[y + n + m][x + n - m],
                    ]
                    .iter()
                    .all(|p| **p == Tree)
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_forest() {
        let input = "#..#\n.##.\n.##.\n#..#\n";

        let expected = vec![
            vec![Tree, Ground, Ground, Tree],
            vec![Ground, Tree, Tree, Ground],
            vec![Ground, Tree, Tree, Ground],
            vec![Tree, Ground, Ground, Tree],
        ];

        let result = generate_forest(input);

        for (y, line) in expected.iter().enumerate() {
            for (x, point) in line.iter().enumerate() {
                assert_eq!(*point, result[y][x]);
            }
        }
    }

    #[test]
    fn test_find_aligned_squares() {
        let input = generate_forest("#..#\n.##.\n.##.\n#..#\n");

        assert_eq!(2, find_aligned_squares(input));
    }

    #[test]
    fn test_find_all_squares() {
        let input =
            generate_forest("#######\n#######\n#######\n#######\n#######\n#######\n#######");

        assert_eq!(196, find_all_squares(input));
    }
}

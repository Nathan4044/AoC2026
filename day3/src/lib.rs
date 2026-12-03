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
    forest
        .iter()
        .enumerate()
        .map(|(y, line)| {
            line.iter()
                .enumerate()
                .filter(|(_, point)| **point == Tree)
                .map(|(x, _)| count_aligned_squares_from_point(x, y, &forest))
                .sum::<u64>()
        })
        .sum()
}

fn count_aligned_squares_from_point(x: usize, y: usize, forest: &Vec<Vec<Point>>) -> u64 {
    (1..(forest.len() - x).min(forest[0].len() - y))
        .filter(|i| {
            vec![&forest[y][x + i], &forest[y + i][x], &forest[y + i][x + i]]
                .iter()
                .all(|p| **p == Tree)
        })
        .count() as u64
}

fn find_all_squares(forest: Vec<Vec<Point>>) -> u64 {
    forest
        .iter()
        .enumerate()
        .map(|(y, line)| {
            line.iter()
                .enumerate()
                .filter(|(_, point)| **point == Tree)
                .map(|(x, _)| count_all_squares_from_point(x, y, &forest))
                .sum::<u64>()
        })
        .sum()
}

fn count_all_squares_from_point(x: usize, y: usize, forest: &Vec<Vec<Point>>) -> u64 {
    (0..(forest[0].len() - x))
        .map(|n| {
            (1..=x)
                .filter(|m| y + n + m < forest.len())
                .filter(|m| !(n == 0 && *m == 0))
                .filter(|m| {
                    vec![
                        &forest[y + m][x + n],
                        &forest[y + n][x - m],
                        &forest[y + n + m][x + n - m],
                    ]
                    .iter()
                    .all(|p| **p == Tree)
                })
                .count()
        })
        .sum::<usize>() as u64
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

use std::collections::{HashMap, HashSet};

pub fn part1(input: &str) -> u64 {
    let grid = build_grid(&parse_input(input));
    let size = grid.len();

    grid[size / 2][size / 2]
}

pub fn part2(input: &str) -> (i64, i64) {
    let mut nodes = parse_input(input);
    let mut grid = build_grid(&nodes);

    let (mut one, mut two, _, _) = find_anchors(&grid);
    let mut three: (i64, i64);
    let mut answer: (i64, i64);

    let one_ref = (47, 30);
    let two_ref = (29, 59);
    let three_ref = (56, 35);

    let diff_ref_one_two = (one_ref.0 - two_ref.0, one_ref.1 - two_ref.1);
    let diff_ref_two_three = (two_ref.0 - three_ref.0, two_ref.1 - three_ref.1);
    let diff_ref_one_three = (one_ref.0 - three_ref.0, one_ref.1 - three_ref.1);

    loop {
        let diff_one_two = (one.0 - two.0, one.1 - two.1);

        if diff_one_two.0 != diff_ref_one_two.0 {
            grid = grid
                .iter()
                .map(|line| line.iter().rev().map(|n| *n).collect())
                .collect()
        }

        if diff_one_two.1 != diff_ref_one_two.1 {
            grid.reverse();
        }

        (one, two, three, answer) = find_anchors(&grid);

        let diff_one_two = (one.0 - two.0, one.1 - two.1);
        let diff_two_three = (two.0 - three.0, two.1 - three.1);
        let diff_one_three = (one.0 - three.0, one.1 - three.1);

        if diff_one_two == diff_ref_one_two
            && diff_two_three == diff_ref_two_three
            && diff_one_three == diff_ref_one_three
        {
            break;
        }
        nodes = parse_input(input);
        grid = build_grid(&nodes);
    }

    let dx = one_ref.0 - one.0;
    let dy = one_ref.1 - one.1;

    (answer.0 + dx, answer.1 + dy)
}

fn find_anchors(grid: &Vec<Vec<u64>>) -> ((i64, i64), (i64, i64), (i64, i64), (i64, i64)) {
    let mut first = (0, 0);
    let mut second = (0, 0);
    let mut third = (0, 0);
    let mut answer = (0, 0);
    let mut count = 0;

    'outer: for (y, line) in grid.iter().enumerate() {
        for (x, node) in line.iter().enumerate() {
            match node {
                1 => {
                    first.0 = x as i64;
                    first.1 = y as i64;
                    count += 1;
                }
                2 => {
                    second.0 = x as i64;
                    second.1 = y as i64;
                    count += 1;
                }
                3 => {
                    third.0 = x as i64;
                    third.1 = y as i64;
                    count += 1;
                }
                2026 => {
                    answer.0 = x as i64;
                    answer.1 = y as i64;
                    count += 1;
                }
                _ => continue,
            }

            if count == 4 {
                break 'outer;
            }
        }
    }

    (first, second, third, answer)
}

fn parse_input(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut result: HashMap<u64, Vec<u64>> = HashMap::new();

    for (key, values) in input.lines().map(|l| parse_line(l)) {
        match result.get_mut(&key) {
            Some(v) => v.append(&mut values.clone()),
            None => {
                result.insert(key, values.clone());
            }
        }

        for value in values {
            match result.get_mut(&value) {
                Some(v) => v.push(key),
                None => {
                    result.insert(value, vec![key]);
                }
            }
        }
    }

    result
}

fn parse_line(line: &str) -> (u64, Vec<u64>) {
    let mut parts = line.split("-");

    let key = parts.next().unwrap().parse().unwrap();

    let values = parts
        .next()
        .unwrap()
        .split(",")
        .map(|n| n.parse().unwrap())
        .collect();

    (key, values)
}

fn build_grid(nodes: &HashMap<u64, Vec<u64>>) -> Vec<Vec<u64>> {
    let mut result = Vec::new();
    let mut visited: HashSet<u64> = HashSet::new();

    let (corner, connections) = nodes
        .iter()
        .filter(|(_, values)| values.len() == 2)
        .next()
        .unwrap();

    result.push(top_row(*corner, connections, &nodes, &mut visited));

    'outer: loop {
        let mut new_row = Vec::new();

        for node in result.last().unwrap() {
            let neighbours = nodes
                .get(node)
                .unwrap()
                .iter()
                .filter(|n| !visited.contains(n))
                .collect::<Vec<&u64>>();

            match neighbours.len() {
                1 => {
                    let next = **neighbours.first().unwrap();
                    visited.insert(next);
                    new_row.push(next);
                }
                0 => break 'outer,
                _ => panic!("oops"),
            }
        }

        result.push(new_row);
    }

    result
}

fn top_row<'a>(
    corner: u64,
    connections: &'a Vec<u64>,
    nodes: &'a HashMap<u64, Vec<u64>>,
    visited: &mut HashSet<u64>,
) -> Vec<u64> {
    let mut row = Vec::new();
    row.push(corner);
    visited.insert(corner);

    let mut edges = connections
        .iter()
        .map(|n| (n, nodes.get(n).unwrap()))
        .filter(|(_, v)| v.len() == 3);

    let mut edge1 = edges.next().unwrap();

    while edge1.1.len() == 3 {
        row.push(*edge1.0);
        visited.insert(*edge1.0);

        if let Some(node) = edge1
            .1
            .iter()
            .map(|n| (n, nodes.get(n).unwrap()))
            .filter(|(n, values)| !visited.contains(n) && values.len() == 3)
            .next()
        {
            edge1 = node;
        } else if let Some(node) = edge1
            .1
            .iter()
            .map(|n| (n, nodes.get(n).unwrap()))
            .filter(|(n, values)| !visited.contains(n) && values.len() == 2)
            .next()
        {
            edge1 = node;
            row.push(*edge1.0);
            visited.insert(*edge1.0);
        } else {
            panic!("oops");
        }
    }

    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

        let mut expected = HashMap::new();
        expected.insert(1, vec![4, 6, 3]);
        expected.insert(2, vec![5, 9]);
        expected.insert(3, vec![1, 8]);
        expected.insert(4, vec![1, 9]);
        expected.insert(5, vec![7, 6, 2]);
        expected.insert(6, vec![9, 8, 1, 5]);
        expected.insert(7, vec![8, 5]);
        expected.insert(8, vec![7, 6, 3]);
        expected.insert(9, vec![6, 2, 4]);

        assert_eq!(expected, parse_input(input));
    }

    #[test]
    fn test_parse_line() {
        let input = "5-7,6,2";

        assert_eq!((5, vec![7, 6, 2]), parse_line(input));
    }
}

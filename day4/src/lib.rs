pub fn part1(input: &str) -> usize {
    input.lines().map(|line| solve_barcode(line)).sum()
}

pub fn part2(input: &str) -> usize {
    solve_barcode(&input.lines().collect::<Vec<&str>>().join(""))
}

fn solve_barcode(barcode: &str) -> usize {
    'main: for i in 1..barcode.len() {
        let mut solution = Vec::new();

        for c in barcode.chars().take(i) {
            solution.push(c);
        }

        let mut chars = barcode.chars().skip(i).peekable();

        while chars.peek().is_some() {
            let chunk = chars.by_ref().take(i).collect::<Vec<char>>();

            for (n, c) in chunk.iter().enumerate() {
                if *c == solution[n] || *c == '?' {
                    continue;
                }

                if solution[n] == '?' {
                    solution[n] = *c;
                } else {
                    continue 'main;
                }
            }
        }

        return solution.len();
    }

    barcode.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_barcode() {
        let tests = vec![
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            (
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
                16,
            ),
        ];

        for test in tests {
            assert_eq!(test.1, solve_barcode(test.0))
        }
    }
}

pub fn part1(seed: &str, start: usize, length: usize) -> String {
    let pass = extend_string(seed, start + length);

    pass[(start - 1)..(start + length - 1)].iter().collect()
}

fn extend_string(input: &str, length: usize) -> Vec<char> {
    let mut result = input.chars().collect::<Vec<char>>();
    let mut n = 1;

    while result.len() < length {
        let mut i = n + n - 1;
        while i >= n {
            result.push(result[i - 1]);

            i -= 1;
        }

        n += 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extend_string() {
        let tests = vec![("abcdea", 6), ("abcdeacbedccaed", 12)];
        let input = "abcde";

        for test in tests {
            assert_eq!(
                test.0,
                extend_string(input, test.1).iter().collect::<String>()
            );
        }
    }

    #[test]
    fn test_part1() {
        let seed = "abcde";
        let start = 60;
        let length = 8;

        assert_eq!("dceacbed", part1(seed, start, length));
    }
}

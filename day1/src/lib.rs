use std::collections::HashMap;

/// Return the product of the top 3 most common occurrences.
///
/// # Example
///
/// ```
/// let input = vec![1, 1, 2, 2, 3, 3, 4];
/// assert_eq!(6, day1::part1(&input));
/// ```
pub fn part1(nums: &Vec<i32>) -> i32 {
    let mut counts = count_occurrences(nums);
    counts.reverse();

    counts.iter().take(3).map(|(n, _)| *n).product()
}

/// Return the product of the top 3 most common occurrences.
///
/// # Example
///
/// ```
/// let input = vec![1, 1, 2, 2, 3, 3, 4];
/// assert_eq!(24, day1::part2(&input));
/// ```
pub fn part2(nums: &Vec<i32>) -> i32 {
    count_occurrences(nums)
        .iter()
        .take(3)
        .map(|(n, _)| *n)
        .product()
}

fn count_occurrences(nums: &Vec<i32>) -> Vec<(i32, i32)> {
    let mut counts: HashMap<i32, i32> = HashMap::new();

    for num in nums {
        match counts.get_mut(&num) {
            Some(n) => *n += 1,
            None => {
                counts.insert(*num, 1);
            }
        };
    }

    let mut counts = counts
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect::<Vec<(i32, i32)>>();

    counts.sort_by_key(|(_, c)| *c);
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_occurrences() {
        let input = vec![
            1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 6,
        ];
        let expected = vec![(6, 1), (5, 2), (4, 3), (3, 4), (2, 5), (1, 6)];

        assert_eq!(expected, count_occurrences(&input));
    }
}

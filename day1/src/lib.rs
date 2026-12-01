use std::collections::HashMap;

pub fn part1(nums: &Vec<i32>) -> i32 {
    let mut counts = count_occurrences(nums);
    counts.reverse();

    counts.iter().take(3).map(|(n, _)| *n).product()
}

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

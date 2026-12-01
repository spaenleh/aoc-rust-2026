use std::collections::HashMap;

advent_of_code::solution!(1);

enum Part {
    One,
    Two,
}

fn parse(input: &str) -> impl Iterator<Item = u64> {
    input.lines().map(|v| v.parse().unwrap_or(1))
}

fn counter(mut acc: HashMap<u64, usize>, value: u64) -> HashMap<u64, usize> {
    *acc.entry(value).or_insert(0) += 1;
    acc
}

fn product_of_values(input: &str, part: Part) -> u64 {
    let mut numbers: Vec<_> = parse(input)
        .fold(HashMap::new(), &counter)
        .into_iter()
        .collect();
    numbers.sort_by_key(|a| a.1);
    match part {
        Part::One => numbers.reverse(),
        Part::Two => (),
    }
    numbers.iter().map(|v| v.0).take(3).product()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(product_of_values(input, Part::One))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(product_of_values(input, Part::Two))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}

advent_of_code::solution!(4);

use std::collections::HashSet;

fn lines_up(sec: &[char], count: usize) -> bool {
    let chunks: Vec<&[char]> = sec.chunks(count).collect();

    // Column i holds item i of every chunk. The short last chunk has no item i,
    // so it's skipped. That has the same effect as padding with "?" and then
    // filtering the "?" values out.
    (0..count).all(|i| {
        let unique: HashSet<char> = chunks
            .iter()
            .filter_map(|c| c.get(i).copied())
            .filter(|&v| v != '?')
            .collect();
        unique.len() <= 1
    })
}

fn smallest_count(sec: &[char]) -> usize {
    (1..=sec.len())
        .find(|&count| lines_up(sec, count))
        .unwrap_or(1)
}

pub fn part_one(input: &str) -> Option<usize> {
    let lines = input.lines();
    let res = lines
        .map(|line| {
            let chars: Vec<char> = line.chars().collect();
            smallest_count(&chars)
        })
        .sum();
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

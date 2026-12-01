use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    // split on lines
    let lines = input.split("\n");
    // convert to numbers
    let numbers = lines
        .fold(HashMap::new(), |mut acc, value| {
            let number: i32 = value.parse().unwrap_or(1);
            *acc.entry(number).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .max_by(|a, b| a.1 >= b.1, 3);
    // compute frequencies
    //
    //sort by count
    //
    //multiply the top 3
    Some(0)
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
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

advent_of_code::solution!(4);

fn lines_up(sec: &[u8], count: usize) -> bool {
    let mut first = vec![b'?'; count];

    for (j, &c) in sec.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        let slot = &mut first[j % count];
        if *slot == b'?' {
            *slot = c;
        } else if *slot != c {
            return false;
        }
    }
    true
}

fn smallest_count(sec: &[u8]) -> usize {
    (1..=sec.len())
        .find(|&count| lines_up(sec, count))
        .unwrap_or(1)
}

pub fn part_one(input: &str) -> Option<usize> {
    let lines = input.lines();
    let res = lines
        .map(|line| {
            let chars = line.as_bytes();
            smallest_count(chars)
        })
        .sum();
    Some(res)
}

pub fn part_two(input: &str) -> Option<usize> {
    let code = input.replace("\n", "");
    let res = smallest_count(code.as_bytes());
    Some(res)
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
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
    #[test]
    fn test_part_marine() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(16));
    }
}

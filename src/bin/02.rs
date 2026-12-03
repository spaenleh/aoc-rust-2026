advent_of_code::solution!(@impl 2, [part_one, 1] [part_one_marine, 3] [part_two, 2]);

pub fn part_one(input: &str) -> Option<usize> {
    let (_, distance) = input
        // remove newline
        .trim()
        .chars()
        .fold(('r', 0), |acc, v| {
            let distance = ['r', 'o', 'y', 'g', 'b', 'v']
                .iter()
                .cycle()
                .skip_while(|&a| a != &acc.0)
                .skip(1)
                .take_while(|&a| a != &v)
                .count()
                + 1;
            (v, acc.1 + distance)
        });
    Some(distance)
}

fn compute_distance(contents: &str) -> i32 {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let colors = contents.chars();
    let mut total_dist = 0;
    let mut old_pos = pattern.iter().position(|&x| x == 'r').unwrap_or(0) as i32;
    for c in colors {
        let new_pos = pattern.iter().position(|&x| x == c).unwrap_or(0) as i32;
        let abs_dist = new_pos - old_pos;
        let dist;
        if abs_dist == 0 {
            dist = 6;
        } else if abs_dist < 0 {
            dist = 6 + abs_dist;
        } else {
            dist = abs_dist;
        }
        old_pos = new_pos;
        total_dist += dist;
    }
    return total_dist;
}

pub fn part_one_marine(input: &str) -> Option<i32> {
    Some(compute_distance(input.trim()))
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("vbgyor\n"), Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

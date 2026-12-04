use itertools::Itertools;

advent_of_code::solution!(4);

fn reproduce_instructions(barcode: &str) -> u64 {
    let barcode = barcode.as_bytes();
    for p in 1..barcode.len() {
        let mut valid = true;
        for i in 0..p {
            let mut it = barcode.iter().skip(i).step_by(p).filter(|b| **b != b'?');
            if !it.all_equal() {
                valid = false;
                break;
            }
        }
        if valid {
            return p as _;
        }
    }
    barcode.len() as _
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .trim_end()
            .lines()
            .map(reproduce_instructions)
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode: String = input.lines().collect();
    Some(reproduce_instructions(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    #[ignore = "the real inputs"]
    fn test_part_one_inputs() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(8048));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    #[ignore = "the real inputs"]
    fn test_part_two_inputs() {
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(1846));
    }
}

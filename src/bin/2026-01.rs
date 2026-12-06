advent_of_code::solution!(2026, 1);

const MAX_NUM: usize = 1000;

fn counts(input: &str) -> Option<[u64; MAX_NUM]> {
    let mut cnt = [0u64; MAX_NUM];
    for line in input.lines() {
        let num = line.parse::<usize>().ok()?;
        cnt[num] += 1;
    }
    Some(cnt)
}

#[inline]
fn candidates(cnt: &[u64]) -> Vec<(u64, u64)> {
    cnt.iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .map(|(val, &c)| (c, val as u64))
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut cand = candidates(&counts(input)?);
    cand.sort_unstable();
    Some(cand.iter().rev().take(3).map(|&(_, val)| val).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut cand = candidates(&counts(input)?);
    cand.sort_unstable();
    Some(cand.iter().take(3).map(|&(_, val)| val).product())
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
    #[ignore = "the real input"]
    fn test_part_one_input() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(261880080));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }

    #[test]
    #[ignore = "the real input"]
    fn test_part_two_input() {
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(80366627));
    }
}

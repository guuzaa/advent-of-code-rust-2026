advent_of_code::solution!(1);

const MAX_NUM: usize = 1000;

pub fn part_one(input: &str) -> Option<u64> {
    let mut cnt = vec![0; MAX_NUM];
    let mut max_seen = 0;
    for lne in input.lines() {
        let num = lne.parse::<usize>().ok()?;
        cnt[num] += 1;
        if num > max_seen {
            max_seen = num;
        }
    }
    let mut top = [(0u64, 0u64); 3];
    for (val, &cnt) in cnt[..=max_seen].iter().enumerate() {
        let candicate = (cnt, val as u64);
        if candicate > top[0] {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = candicate;
        } else if candicate > top[1] {
            top[2] = top[1];
            top[1] = candicate;
        } else if candicate > top[2] {
            top[2] = candicate;
        }
    }

    Some(top.into_iter().map(|(_, val)| val).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut cnt = [0u64; MAX_NUM];
    let mut max_seen = 0usize;
    for lne in input.lines() {
        let num = lne.parse::<usize>().ok()?;
        cnt[num] += 1;
        if max_seen < num {
            max_seen = num;
        }
    }
    let mut bottom = [(u64::MAX, MAX_NUM as u64); 3];
    for (val, &cnt) in cnt[..=max_seen]
        .iter()
        .enumerate()
        .filter(|item| *item.1 > 0)
    {
        let candidate = (cnt, val as u64);
        if candidate < bottom[0] {
            bottom[2] = bottom[1];
            bottom[1] = bottom[0];
            bottom[0] = candidate;
        } else if candidate < bottom[1] {
            bottom[2] = bottom[1];
            bottom[1] = candidate;
        } else if candidate < bottom[2] {
            bottom[2] = candidate;
        }
    }
    Some(bottom.into_iter().map(|item| item.1).product())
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

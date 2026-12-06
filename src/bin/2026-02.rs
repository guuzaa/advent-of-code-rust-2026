advent_of_code::solution!(2026, 2);

#[inline]
fn idx_of(c: u8) -> Option<usize> {
    match c {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

#[inline]
fn dist(from: usize, to: usize) -> u64 {
    ((to + 6 - from - 1) % 6 + 1) as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut dis = 0;
    let mut cur = 0;
    for color in input.trim().bytes() {
        let idx = idx_of(color)?;
        dis += dist(cur, idx);
        cur = idx;
    }
    Some(dis)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut color_cnt = [0u64; 6];
    let mut n = 0;
    for color in input.trim().bytes() {
        let idx = idx_of(color)?;
        color_cnt[idx] += 1;
        n += 1;
    }

    let mut sum_dis = 0;
    let mut cur = 0;
    for _ in 0..n {
        let (best_idx, max_dis) = (0..6)
            .filter(|&idx| color_cnt[idx] > 0)
            .map(|idx| (idx, dist(cur, idx)))
            .max_by_key(|&(_, dis)| dis)?;
        cur = best_idx;
        sum_dis += max_dis;
        color_cnt[cur] -= 1;
    }

    Some(sum_dis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35));
    }

    #[test]
    #[ignore = "the real input"]
    fn test_part_one_inputs() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(3672));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35));
    }

    #[test]
    #[ignore = "the real input"]
    fn test_part_two_inputs() {
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(5959));
    }
}

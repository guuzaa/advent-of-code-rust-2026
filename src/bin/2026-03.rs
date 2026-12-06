advent_of_code::solution!(2026, 3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid = input
        .trim()
        .lines()
        .map(|line| {
            line.bytes()
                .map(|b| i32::from(b == b'#'))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let (h, w) = (grid.len(), grid.first()?.len());
    let mut cnt = 0;
    for i in 0..h - 1 {
        for j in 0..w - 1 {
            if grid[i][j] == 0 {
                continue;
            }

            for d in 1..(h - i).min(w - j) {
                if grid[i][j] + grid[i + d][j] + grid[i][j + d] + grid[i + d][j + d] == 4 {
                    cnt += 1;
                }
            }
        }
    }
    Some(cnt)
}

#[inline]
fn square_cnt(grid: &[Vec<i32>], i: usize, j: usize, d: usize) -> u64 {
    (0..d)
        .filter(|&k| {
            grid[i][j + k] + grid[i + k][j + d] + grid[i + d][j + d - k] + grid[i + d - k][j] == 4
        })
        .count() as _
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = input
        .trim()
        .lines()
        .map(|line| {
            line.bytes()
                .map(|b| i32::from(b == b'#'))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let (h, w) = (grid.len(), grid.first()?.len());
    let mut cnt = 0;
    for i in 0..h - 1 {
        for j in 0..w - 1 {
            for d in 1..(h - i).min(w - j) {
                cnt += square_cnt(&grid, i, j, d);
            }
        }
    }
    Some(cnt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    #[ignore = "the real inputs"]
    fn test_part_one_inputs() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(309));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    #[ignore = "the real inputs"]
    fn test_part_two_inputs() {
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(1321));
    }
}

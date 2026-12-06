use std::collections::{HashSet, VecDeque};

advent_of_code::solution!(2026, 5);

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse_buttons(input: &str) -> Option<Vec<Button>> {
    input
        .split_ascii_whitespace()
        .map(|token| {
            let label = &token[1..token.len() - 1];
            match label {
                "oct" => Some(Button::Oct),
                "bksp" => Some(Button::Bksp),
                _ if label.starts_with('*') => Some(Button::Mul(label[1..].parse().ok()?)),
                _ if label.starts_with('/') => Some(Button::Div(label[1..].parse().ok()?)),
                _ if label.contains("->") => {
                    let mut parts = label.split("->");
                    let a = parts.next()?.to_string();
                    let c = parts.next()?.to_string();
                    Some(Button::Replace(a, c))
                }
                _ => Some(Button::Append(label.parse().ok()?)),
            }
        })
        .collect()
}

fn press(val: u64, button: &Button) -> Option<u64> {
    match button {
        Button::Oct => {
            let oct = format!("{:o}", val);
            oct.parse::<u64>().ok()
        }
        Button::Bksp => {
            if val < 10 {
                Some(0)
            } else {
                let s = val.to_string();
                s[..s.len() - 1].parse::<u64>().ok()
            }
        }
        Button::Mul(multip) => Some(val * multip),
        Button::Div(div) => Some(val / div),
        Button::Replace(a, c) => {
            let replaced = val.to_string().replace(a, c);
            replaced.parse::<u64>().ok()
        }
        Button::Append(digit) => {
            if val == 0 {
                Some(*digit)
            } else {
                let concatenated = format!("{}{}", val, digit);
                concatenated.parse::<u64>().ok()
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input)?;
    let mut seen = HashSet::from([0u64]);
    let mut frontier = Vec::from([0u64]);
    for _ in 0..3 {
        let mut nxt = vec![];
        for v in frontier {
            for button in &buttons {
                let val = press(v, button)?;
                if seen.insert(val) {
                    nxt.push(val);
                }
            }
        }
        frontier = nxt;
    }

    Some(seen.into_iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input)?;
    let mut seen = [false; 10000];
    let mut queue = VecDeque::from([0u64]);
    seen[0] = true;
    let mut sum = 0u64;
    while let Some(v) = queue.pop_front() {
        sum += v;
        for button in &buttons {
            let val = press(v, button)?;
            if val <= 9999 && !seen[val as usize] {
                seen[val as usize] = true;
                queue.push_back(val);
            }
        }
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    #[ignore = "the real inputs"]
    fn test_part_one_inputs() {
        let result = part_one(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(17893));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }

    #[test]
    #[ignore = "the real inputs"]
    fn test_part_two_inputs() {
        let result = part_two(&advent_of_code::template::read_file("inputs", DAY));
        assert_eq!(result, Some(45651060));
    }
}

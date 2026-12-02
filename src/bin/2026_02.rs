use core::panic;
use std::collections::HashMap;

fn part_one(input: &str) -> Option<String> {
    let mut steps = 0;
    let mut cursor = 0;
    for c in input.chars() {
        let step = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!()
        };
        if (step <= cursor) {
            steps += (step + 6) - cursor;
        } else {
            steps += step - cursor;
        }
        cursor = step;
    }
    Some(steps.to_string())
}

fn part_two(input: &str) -> Option<String> {
    let mut steps = 1;
    let mut pool = Vec::from([0,0,0,0,0,0]);
    for c in input.chars() {
        let pos = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!()
        };
        pool[pos] += 1;
    }

    let mut diff = 1;
    steps = pool[0] * 6;
    for i in (1..6).rev() {
        if pool[i] > 0 {
            steps += 6 * pool[i] - diff;
            diff = 0;
        }
        diff += 1;
    }

    Some(steps.to_string())
}

fn main() {
    let input = aoc::utils::load_input("inputs", 2026, 02);
    aoc::solve!(1, part_one, &input);
    aoc::solve!(2, part_two, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = aoc::utils::load_input("examples", 2026, 02);
        assert_eq!(part_one(&input), Some("35".to_string()));
    }

    #[test]
    fn test_part_two() {
        let input = aoc::utils::load_input("examples", 2026, 02);
        assert_eq!(part_two(&input), Some("33".to_string()));
    }
}

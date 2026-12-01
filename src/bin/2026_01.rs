use std::collections::HashMap;

use aoc::utils;
use itertools::Itertools;

fn part_one(input: &str) -> Option<String> {
    let mut m = HashMap::new();
    for v in utils::read_list::<u32>(input) {
        let base: u32 = *m.get(&v).unwrap_or(&0);
        m.insert(v, base + 1);
    }
    let res = m.iter().sorted_by(|a,b| b.1.cmp(a.1)).take(3).fold(1, |tot, curr| tot * curr.0);
    Some(res.to_string())
}

fn part_two(input: &str) -> Option<String> {
    let mut m = HashMap::new();
    for v in utils::read_list::<u32>(input) {
        let base: u32 = *m.get(&v).unwrap_or(&0);
        m.insert(v, base + 1);
    }
    let res = m.iter().sorted_by(|a,b| a.1.cmp(b.1)).take(3).fold(1, |tot, curr| tot * curr.0);
    Some(res.to_string())
}

fn main() {
    let input = aoc::utils::load_input("inputs", 2026, 01);
    aoc::solve!(1, part_one, &input);
    aoc::solve!(2, part_two, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = aoc::utils::load_input("examples", 2026, 01);
        assert_eq!(part_one(&input), Some(String::from("186276")));
    }

    #[test]
    fn test_part_two() {
        let input = aoc::utils::load_input("examples", 2026, 01);
        assert_eq!(part_two(&input), Some(String::from("193050")));
    }
}

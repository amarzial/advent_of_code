use std::{collections::HashSet, println};

fn find_min_pat(pattern: &str) -> usize {
    for i in 1..(pattern.len()) {
        if (0..i).all(|w| {
            let s: HashSet<char> = pattern.chars().skip(w).step_by(i).collect();
            s.len() == 1 || (s.len() == 2 && s.contains(&'?'))
        }) {
            return i;
        }
    }
    pattern.len()
}

fn part_one(input: &str) -> Option<String> {
    let codes = input.lines().collect::<Vec<&str>>();
    Some(
        (codes.iter()
        .map(|line| {
            find_min_pat(line)
        })
        .sum::<usize>() as usize).to_string()
    )
}

fn part_two(input: &str) -> Option<String> {
    let stripped = input.replace('\n', &"");
    Some(find_min_pat(&stripped).to_string())
}

fn main() {
    let input = aoc::utils::load_input("inputs", 2026, 04);
    aoc::solve!(1, part_one, &input);
    aoc::solve!(2, part_two, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = aoc::utils::load_input("examples", 2026, 04);
        assert_eq!(part_one(&input), Some(16.to_string()));
    }

    #[test]
    fn test_part_two() {
        let input = aoc::utils::load_input("examples", 2026, 04);
        assert_eq!(part_two(&input), None);
    }
}

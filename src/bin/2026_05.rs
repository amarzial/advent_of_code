use std::{collections::HashSet, hash::Hash};

use pathfinding::directed::dfs::dfs_reach;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum Op {
    Num,
    Mul,
    Div,
    Set,
    Oct,
    Back
}

#[derive(Clone)]
struct Button {
    op: Op,
    other: Option<i32>,
    value: Option<i32>
}

impl Button {
    fn from(val: &str) -> Self {
        let content = val.trim_matches(['[', ']']);
        let first = content.chars().nth(0).unwrap();
        let op;
        let mut value = None;
        let mut other = None;
        if content == "bksp" {
            op = Op::Back;
        } else if content == "oct" {
            op = Op::Oct;
        } else if content.chars().nth(1).unwrap_or(' ') == '-' {
            op = Op::Set;
            let mut parts = content.split("->");
            other = Some(parts.next().unwrap().parse::<i32>().unwrap());
            value = Some(parts.next().unwrap().parse::<i32>().unwrap());
        } else if !first.is_digit(10){
            op = match first {
                '*' => Op::Mul,
                '/' => Op::Div,
                _ => panic!()
            };
            value = Some(content[1..content.len()].parse().unwrap())
        } else {
            op = Op::Num;
            value = Some(content.parse::<i32>().unwrap());
        }
        Button{op: op, value: value, other: other}
    }
}

struct Microwave {
    display: i64,
    buttons: Vec<Button>
}

impl Microwave {
    fn from(input: &str) -> Self {
        Microwave{display: 0, buttons: input.split_ascii_whitespace().map(Button::from).collect()}
    }

    fn apply(display: i64, btn: Button) -> i64 {
        let res = match btn.op {
            Op::Num => {
                display * 10 + btn.value.unwrap() as i64
            },
            Op::Mul => {
                display * btn.value.unwrap() as i64
            },
            Op::Div => {
                display / btn.value.unwrap() as i64
            },
            Op::Set => {
                    display.to_string()
                        .replace(
                            &btn.other.unwrap().to_string(), 
                            &btn.value.unwrap().to_string()
                        ).parse::<i64>().unwrap()
            },
            Op::Oct => {
                let d = format!("{:o}", display);
                d.parse::<i64>().unwrap()
            },
            Op::Back => {
                display / 10
            }
        };
        res
    }

    fn reachable1(self) -> HashSet<i64> {
        let nodes = dfs_reach((self.display, 0), |curr| {
            if curr.1 >= 3 {
                Vec::new()
            } else {
                self.buttons.iter().map(|b| (Microwave::apply(curr.0, b.clone()), curr.1 + 1)).collect::<Vec<(i64, i32)>>()
            }
        });
        nodes.map(|c| c.0).collect()
    }

    fn reachable2(self) -> HashSet<i64> {
        let mut reached: HashSet<i64> = HashSet::new();
        let nodes = dfs_reach((self.display, 0), |curr| {
            let next = self.buttons.iter()
                .map(|b| {
                    let nextval = Microwave::apply(curr.0, b.clone());
                    if reached.contains(&nextval) || nextval >= 10000 {
                        return None;
                    }
                    reached.insert(nextval);
                    Some((nextval, curr.1 + 1))
                })
                .filter(|v| !v.is_none() && v.unwrap().0 < 10000)
                .map(|v| v.unwrap())
                .collect::<Vec<(i64, i32)>>();
            
            next
        });
        nodes.map(|c| c.0).collect()
    }
}

fn part_one(input: &str) -> Option<String> {
    let oven = Microwave::from(input);
    let reach = oven.reachable1();

    Some(reach.iter().sum::<i64>().to_string())
}

fn part_two(input: &str) -> Option<String> {
    let oven = Microwave::from(input);
    let reach = oven.reachable2();

    Some(reach.iter().sum::<i64>().to_string())
}

fn main() {
    let input = aoc::utils::load_input("inputs", 2026, 05);
    aoc::solve!(1, part_one, &input);
    aoc::solve!(2, part_two, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = aoc::utils::load_input("examples", 2026, 05);
        assert_eq!(part_one(&input), Some("4268".to_string()));
    }

    #[test]
    fn test_part_two() {
        let input = aoc::utils::load_input("examples", 2026, 05);
        assert_eq!(part_two(&input), Some("35332647".to_string()));
    }
}

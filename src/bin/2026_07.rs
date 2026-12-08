use std::collections::HashMap;

use aoc::helpers::coordinate::Coordinate;

type Coord = Coordinate<i32>;

#[derive(Clone)]
enum Position {
    From(Coord, String),
    Between(String, String),
}

struct Location {
    name: String,
    coord: Option<Coord>,
    reference: Option<Position>,
}

impl Location {
    fn parse(input: &str) -> Self {
        let (name, inst) = input.split_once(" is ").unwrap();
        let (reference, coord) = match inst.chars().next().unwrap() {
            'a' => {
                let pair = inst[3..inst.len()].split_once(',')
                .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
                (None, Some(Coord::new(pair.0, pair.1)))
            },
            'b' => {
                let pair = inst[8..inst.len()].split_once(" and ").unwrap();
                (Some(Position::Between(pair.0.to_string(), pair.1.to_string())), None)
            }
            _ => {
                let (offset, target) = inst.split_once(" from ").unwrap();
                let pair = offset.split_once(',')
                .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
                (Some(Position::From(Coord::new(pair.0, pair.1), target.to_string())), None)
            }
        };
        Location { name: name.to_string(), reference: reference, coord: coord}
    }
}

struct LocList {
    instructions: HashMap<String, Location>
}

impl LocList {
    fn parse(input: &str) -> Self {
        let mut hm = HashMap::new();
        for loc in input.lines()
        .map(|l| Location::parse(l)).collect::<Vec<Location>>() {
            hm.insert(loc.name.clone(), loc);
        }
        LocList { instructions:  hm}
    }

    fn resolve(&mut self, name: &str) {
        let inst = self.instructions.get(name).unwrap();
        // println!("{}", name);
        if inst.coord.is_some() {
            return;
        }
        let refer = inst.reference.clone().unwrap();
        let pos = match refer {
            Position::From(c, t) => {
                self.resolve(&t);
                self.instructions.get(&t).unwrap().coord.unwrap() + c.clone()
            },
            Position::Between(a, b) => {
                self.resolve(&a);
                self.resolve(&b);
                let ca = self.instructions.get(&a).unwrap().coord.unwrap();
                let cb = self.instructions.get(&b).unwrap().coord.unwrap();
                Coord::new((ca.x + cb.x) / 2, (ca.y + cb.y) / 2)
            },
        };
        self.instructions.get_mut(name).unwrap().coord = Some(pos);
    }
}

fn part_one(input: &str) -> Option<String> {
    let mut il = LocList::parse(input);
    il.resolve("SHOVEL");
    let pos = il.instructions.get("SHOVEL").unwrap().coord.unwrap();
    Some(format!("{},{}", pos.x, pos.y))
}

fn part_two(input: &str) -> Option<String> {
    let mut il = LocList::parse(input);
    il.resolve("X");
    let pos = il.instructions.get("X").unwrap().coord.unwrap();
    Some(format!("{},{}", pos.x, pos.y))
}

fn main() {
    let input = aoc::utils::load_input("inputs", 2026, 07);
    aoc::solve!(1, part_one, &input);
    aoc::solve!(2, part_two, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = aoc::utils::load_input("examples", 2026, 07);
        assert_eq!(part_one(&input), Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let input = aoc::utils::load_input("examples", 2026, 07);
        assert_eq!(part_two(&input), None);
    }
}

use std::{collections::{HashMap, HashSet}, println};

use aoc::helpers::{coordinate::Coordinate};

fn build_map(input: &str) -> HashMap<i32, HashSet<i32>> {
    let mut nodes: HashMap<i32, HashSet<i32>> = HashMap::new();
    for line in input.lines() {
        let mut parts = line.split('-');
        let left: i32 = parts.next().unwrap().parse().unwrap();
        let right: HashSet<i32> = parts.next().unwrap()
        .split(',').map(|f| f.parse().unwrap()).collect();
        for e in right.iter() {
            if !nodes.contains_key(e) {
                nodes.insert(*e, HashSet::new());
            }
            nodes.get_mut(e).unwrap().insert(left);
        }
        if !nodes.contains_key(&left) {
            nodes.insert(left, HashSet::new());
        }
        nodes.get_mut(&left).unwrap().extend(right);
    }
    nodes
}

fn parse_input(input: &str) -> (HashMap<Coordinate<i32>, i32>, HashMap<i32, Coordinate<i32>>) {
    let map = build_map(input);
    let vertices: HashSet<i32> = map.iter().filter(|f| f.1.len() == 2).map(|f| *f.0).collect();
    let borders: HashSet<i32> = map.iter().filter(|f| f.1.len() <= 3).map(|f| *f.0).collect();
    let mut inner: HashSet<i32> = map.iter().filter(|f| f.1.len() == 4).map(|f| *f.0).collect();
    let mut grid: HashMap<Coordinate<i32>, i32> = HashMap::new();
    let mut rev_grid: HashMap<i32, Coordinate<i32>> = HashMap::new();
    let first = *vertices.iter().next().unwrap();
    let mut current = first;


    let mut dir = Coordinate::new(1, 0);
    let mut pos = Coordinate::new(0, 0);
    let mut visited = HashSet::new();
    visited.insert(first);
    loop {
        grid.insert(pos, current);
        rev_grid.insert(current, pos);
        pos += dir;

        current = *map.get(&current).unwrap().iter().filter(|c| borders.contains(c) && !visited.contains(*c)).next().unwrap_or(&first);
        visited.insert(current);
        if current == first {
            break;
        }
        if vertices.contains(&current) {
            dir = Coordinate::new(-dir.y, dir.x);
        }
    }

    let max = *rev_grid.values().max().unwrap();
    for y in 1..(max.y) {
        for x in 1..(max.x) {
            let found = [
                Coordinate::new(x - 1 + 1,y - 1 + 0),
                Coordinate::new(x - 1 + 0,y - 1 + 1)
            ].iter().fold(HashSet::new(), |acc, curr| {
                let n = grid.get(curr).unwrap();
                let touched: HashSet<i32> = map.get(n).unwrap().iter().copied().filter(|c| !visited.contains(c)).collect();
                if acc.is_empty() {
                    touched
                } else {
                    acc.intersection(&touched).copied().collect()
                }
            }).iter().next().unwrap().clone();
            visited.insert(found);
            let cd = Coordinate::new(x, y);
            grid.insert(cd, found);
            rev_grid.insert(found, cd);
            inner.remove(&found);
        }
    }
    (grid, rev_grid)
}

fn part_one(input: &str) -> Option<String> {
    let (grid, _rev) = parse_input(input);
    let max = grid.keys().max().unwrap();

    Some(grid.get(&Coordinate::new(max.x / 2, max.y / 2)).unwrap().to_string())
}

fn part_two(input: &str) -> Option<String> {
    let (_grid, rev) = parse_input(input);

    let p1 = Coordinate::new(47, 30);
    let p2 = Coordinate::new(29, 59);
    let p3 = Coordinate::new(56, 35);

    let (rot, off) = find_transform(&rev, &[(1, p1), (2, p2), (3, p3)]).unwrap();
    let to_target = |c: Coordinate<i32>| rotate(rot, c) + off;

    let p2026 = rev.get(&2026).unwrap();
    let coords = to_target(*p2026);

    Some(format!("{},{}", coords.x, coords.y))
}

type Rot = [[i32; 2]; 2];

const ROTS: [Rot; 8] = [
    [[1, 0], [0, 1]], [[0, -1], [1, 0]], [[-1, 0], [0, -1]], [[0, 1], [-1, 0]],
    [[-1, 0], [0, 1]], [[1, 0], [0, -1]], [[0, 1], [1, 0]], [[0, -1], [-1, 0]],
];

fn rotate(m: Rot, c: Coordinate<i32>) -> Coordinate<i32> {
    Coordinate::new(m[0][0] * c.x + m[0][1] * c.y, m[1][0] * c.x + m[1][1] * c.y)
}

fn find_transform(rev: &HashMap<i32, Coordinate<i32>>, targets: &[(i32, Coordinate<i32>)]) -> Option<(Rot, Coordinate<i32>)> {
    let (id0, t0) = targets[0];
    ROTS.iter().find_map(|&m| {
        let off = t0 - rotate(m, rev[&id0]);
        targets.iter().all(|(id, t)| rotate(m, rev[id]) + off == *t).then_some((m, off))
    })
}

fn main() {
    let input = aoc::utils::load_input("inputs", 2026, 06);
    aoc::solve!(1, part_one, &input);
    aoc::solve!(2, part_two, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = aoc::utils::load_input("examples", 2026, 06);
        assert_eq!(part_one(&input), Some(6.to_string()));
    }

    #[test]
    fn test_part_two() {
        let input = aoc::utils::load_input("examples", 2026, 06);
        assert_eq!(part_two(&input), None);
    }
}

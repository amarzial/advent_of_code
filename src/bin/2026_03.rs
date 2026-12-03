use aoc::helpers::coordinate::Coordinate;

struct Grid {
    width: usize,
    height: usize,
    data: Vec<Vec<char>>,
}

fn count_squares(grid: &Grid, x: usize, y: usize) -> usize {
    let mut count = 0;
    let mut size = 1;
    while size + x < grid.width && size + y < grid.height {
        if grid.data[y][x] == '#' && grid.data[y + size][x] == '#' && grid.data[y][x + size] == '#' && grid.data[y + size][x + size] == '#' {
            count += 1;
        }
        size += 1;
    }
    count
}

fn count_squares_with_rotation(grid: &Grid, x: usize, y: usize) -> usize {
    let mut count = 0;

    let first = Coordinate::new(x as isize, y as isize);
    for cur_y in y..grid.height {
        for cur_x in (x + 1)..grid.width {
            if grid.data[cur_y][cur_x] == '#' {
                let p1 = Coordinate::new(cur_x as isize, cur_y as isize);
                let diff = p1 - first;
                let p2 = p1 + Coordinate::new(-diff.y, diff.x);
                let p3 = p2 + Coordinate::new(-diff.x, -diff.y);
                
                //bounds check
                if p2.x < 0 || p2.y < 0 || p3.x < 0 || p3.y < 0 || p2.x >= grid.width as isize || p2.y >= grid.height as isize || p3.x >= grid.width as isize || p3.y >= grid.height as isize {
                    continue;
                }
                if grid.data[p2.y as usize][p2.x as usize] == '#' && grid.data[p3.y as usize][p3.x as usize] == '#' {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part_one(input: &str) -> Option<String> {
    let g = input.lines().map(|l| l.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
    let grid = Grid {
        width: g[0].len(),
        height: g.len(),
        data: g,
    };

    let mut count = 0;
    for y in 0..(grid.height - 1) {
        for x in 0..(grid.width - 1) {
            count += count_squares(&grid, x, y);
        }
    }

    Some(count.to_string())
}

fn part_two(input: &str) -> Option<String> {
    let g = input.lines().map(|l| l.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
    let grid = Grid {
        width: g[0].len(),
        height: g.len(),
        data: g,
    };

    let mut count = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.data[y][x] == '#' {
                count += count_squares_with_rotation(&grid, x, y);
            }
        }
    }

    Some(count.to_string())
}

fn main() {
    let input = aoc::utils::load_input("inputs", 2026, 03);
    aoc::solve!(1, part_one, &input);
    aoc::solve!(2, part_two, &input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = aoc::utils::load_input("examples", 2026, 03);
        assert_eq!(part_one(&input), Some("30".to_string()));
    }

    #[test]
    fn test_part_two() {
        let input = aoc::utils::load_input("examples", 2026, 03);
        assert_eq!(part_two(&input), Some("196".to_string()));
    }
}

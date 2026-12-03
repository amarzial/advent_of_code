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
    let mut size = 1;
    while size < grid.width && size < grid.height {
        if (y + size < grid.height && x + size < grid.width) && (grid.data[y][x] == '#' && grid.data[y + size][x] == '#' && grid.data[y][x + size] == '#' && grid.data[y + size][x + size] == '#') {
            count += 1;
        }
        let basex = x as i32;
        let basey = y as i32;
        for i in 0..((grid.width).max(grid.height) as i32) {
            let x_inc = (size as i32) - i;
            let y_inc = 1 + i;
            let v1 = (basey + y_inc, basex + x_inc);
            let v2 = (v1.0 + x_inc, v1.1 - y_inc);
            let v3 = (v2.0 - y_inc, v2.1 - x_inc);

            if v1.1 == basex {
                break;
            }

            if v1.0 >= (grid.height as i32) || v1.1 >= (grid.width as i32) || v2.0 >= (grid.height as i32) || v2.1 >= (grid.width as i32) || v3.0 >= (grid.height as i32) || v3.1 >= (grid.width as i32) || v1.0 < 0 || v1.1 < 0 || v2.0 < 0 || v2.1 < 0 || v3.0 < 0 || v3.1 < 0 {
                continue;
            }

            if grid.data[y][x] == '#' && grid.data[v1.0 as usize][v1.1 as usize] == '#' && grid.data[v2.0 as usize][v2.1 as usize] == '#' && grid.data[v3.0 as usize][v3.1 as usize] == '#' {
                count += 1;
            }
        }
        size += 1;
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
    for y in 0..grid.height {
        for x in 0..grid.width {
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
            count += count_squares_with_rotation(&grid, x, y);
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

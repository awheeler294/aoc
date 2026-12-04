use crate::util::grid::{Grid, Point};

pub fn solve(input: &[&str]) -> String {
    let part_1 = solve_part_1(input);
    let part_2 = solve_part_2(input);

    format!(" Part1: {part_1} \n Part2: {part_2}")
}

fn solve_part_1(input: &[&str]) -> u32 {
    let grid = Grid::parse_char(input);

    let mut count = 0;

    for y in 0..grid.height - 1 {
        for x in 0..grid.width - 1 {
            let position = Point::new(x, y);

            if grid[&position] == '#' {
                let bound = std::cmp::min(grid.width - position.x, grid.height - position.x);

                for d in 1..bound {
                    if Some(&'#') == grid.get(&Point::new(position.x + d, position.y))
                        && Some(&'#') == grid.get(&Point::new(position.x + d, position.y + d))
                        && Some(&'#') == grid.get(&Point::new(position.x, position.y + d))
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn solve_part_2(input: &[&str]) -> u32 {
    let grid = Grid::parse_char(input);

    let mut count = 0;

    for y in 0..grid.height - 1 {
        for x in 0..grid.width - 1 {
            let position = Point::new(x, y);

            if grid[&position] == '#' {
                if Some(&'#') == grid.get(&Point::new(position.x + 1, position.y))
                    && Some(&'#') == grid.get(&Point::new(position.x + 1, position.y + 1))
                    && Some(&'#') == grid.get(&Point::new(position.x, position.y + 1))
                {
                    count += 1;
                }

                for d in 2..std::cmp::min(grid.width, grid.height) {
                    count += count_squares_rotated(&grid, &position, d)
                }
            }
        }
    }

    count
}

fn count_squares_rotated(grid: &Grid<char>, position: &Point, length: usize) -> u32 {
    if grid.get(position) != Some(&'#') {
        return 0;
    }

    let mut count = 0;

    for skew in 0..length {
        let ur = Point::new(position.x + length - skew, position.y + skew);
        if skew > ur.x {
            continue;
        }
        let lr = Point::new(ur.x - skew, ur.y + length - skew);
        if length > lr.x + skew {
            continue;
        }
        let ll = Point::new(lr.x + skew - length, lr.y - skew);
        if grid.get(&ur) == Some(&'#') && grid.get(&lr) == Some(&'#') && grid.get(&ll) == Some(&'#')
        {
            count += 1;
        }
    }

    count
}

#[cfg(test)]
mod tests {

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_solve_part_1() {
        #[rustfmt::skip]
        let cases = [
            (vec![
                "#...#",
                ".....",
                ".....",
                ".....",
                "#...#",
            ], 1),
            
            (vec![
                ".#..#",
                ".....",
                ".....",
                ".#..#",
                ".....",
            ], 1),

            (vec![
                ".....",
                ".....",
                ".##..",
                ".##..",
                ".....",
            ], 1),
            
            (vec![
                "#.###",
                ".##.#",
                "##.##",
                ".#.#.",
                ".##.#",
            ], 1),

            (vec![
                "#..#",
                ".##.",
                ".##.",
                "#..#",
            ], 2),

            (vec![
                "#...#",
                ".....",
                "..#.#",
                ".....",
                "#.#.#",
            ], 2),

            (vec![
                "#...#..",
                ".......",
                "..#...#",
                ".......",
                "#...#..",
                ".......",
                "..#...#",
            ], 2),

            (vec![
                ".##..",
                ".##.#",
                ".....",
                "#.##.",
                "..##.",
            ], 2),

            (vec![
                "#.#.#",
                ".....",
                "#.#.#",
                ".....",
                "#.#.#",
            ], 5),

            (vec![
                "#####",
                "#####",
                "#####",
                "#####",
                "#####",
            ], 30),
        ];

        for (input, expected) in cases {
            let actual = solve_part_1(&input);

            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn test_solve_part_2() {
        #[rustfmt::skip]
        let cases = [
            (vec![
                "#...#",
                ".....",
                ".....",
                ".....",
                "#...#",
            ], 1),
            
            (vec![
                ".#...",
                "....#",
                ".....",
                "#....",
                "...#.",
            ], 1),

            (vec![
                "..#..",
                ".....",
                "#...#",
                ".....",
                "..#..",
            ], 1),
            
            (vec![
                "....#..",
                ".......",
                "#......",
                ".......",
                "......#",
                ".......",
                "..#....",
            ], 1),

            (vec![
                "#..#..#",
                ".......",
                ".......",
                "#..#..#",
                ".......",
                ".......",
                "#..#..#",
            ], 6),

            (vec![
                "..#....",
                "....#..",
                ".#....#",
                "...#...",
                "#....#.",
                "..#....",
                "....#..",
            ], 6),

            (vec![
                "#.###",
                ".##.#",
                "##.##",
                ".#.#.",
                ".##.#",
            ], 5),

            (vec![
                "#######",
                "#######",
                "#######",
                "#######",
                "#######",
                "#######",
                "#######",
            ], 196),
        ];

        for (input, expected) in cases {
            let actual = solve_part_2(&input);

            assert_eq!(actual, expected);
        }
    }
}

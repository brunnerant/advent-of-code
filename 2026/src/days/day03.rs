use std::str::FromStr;

use crate::{Problem, grid::Grid};

pub struct Day03 {
    tree_positions: Vec<(usize, usize)>,
    grid: Grid<bool>,
    width: usize,
    height: usize,
}

impl Day03 {
    fn has_tree(&self, x: usize, y: usize) -> bool {
        self.grid.get(x, y).is_some_and(|&x| x)
    }
}

impl FromStr for Day03 {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut tree_positions = Vec::new();
        let mut width = None;
        let mut height = 0;
        for (y, line) in input.lines().enumerate() {
            if let Some(w) = width
                && w != line.len()
            {
                return Err("Lines with different lengths".to_string());
            }
            width = Some(line.len());
            height += 1;
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    tree_positions.push((x, y));
                } else if c != '.' {
                    return Err(format!("Invalid character '{}'", c));
                }
            }
        }
        let width = width.unwrap_or_default();
        let mut grid = Grid::constant(width, height, false);
        for &(x, y) in &tree_positions {
            *grid.get_mut(x, y).unwrap() = true;
        }

        Ok(Self {
            tree_positions,
            grid,
            width,
            height,
        })
    }
}

impl Problem for Day03 {
    fn part1(&self) -> usize {
        let mut rows = vec![Vec::new(); self.height];
        let mut cols = vec![Vec::new(); self.width];
        for &(x, y) in self.tree_positions.iter() {
            rows[y].push(x);
            cols[x].push(y);
        }

        let mut count = 0;
        for (y0, row) in rows[..self.height - 1].iter().enumerate() {
            for (i, &x0) in row.iter().enumerate() {
                // From the top left corner, walk down and right simultaneously
                let col = &cols[x0];
                let mut i = i + 1;
                let mut j = col.partition_point(|&y| y <= y0);
                while i < row.len() && j < col.len() {
                    let dx = row[i] - x0;
                    let dy = col[j] - y0;
                    if dx < dy {
                        i += 1;
                    } else if dy < dx {
                        j += 1;
                    } else {
                        if self.has_tree(row[i], col[j]) {
                            count += 1;
                        }
                        i += 1;
                        j += 1;
                    }
                }
            }
        }

        count
    }

    fn part2(&self) -> usize {
        (0..self.tree_positions.len())
            .flat_map(|i| (i + 1..self.tree_positions.len()).map(move |j| (i, j)))
            .filter(|&(i, j)| {
                let (p1x, p1y) = self.tree_positions[i];
                let (p2x, p2y) = self.tree_positions[j];
                if p1x >= p2x {
                    return false;
                }
                let dx = p2x - p1x;
                let dy = p2y - p1y;
                self.has_tree(p1x + dy, p1y.wrapping_sub(dx))
                    && self.has_tree(p2x + dy, p2y.wrapping_sub(dx))
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::Day03;
    use crate::Problem;

    fn part1(input: &str) -> usize {
        input.parse::<Day03>().unwrap().part1()
    }

    fn part2(input: &str) -> usize {
        input.parse::<Day03>().unwrap().part2()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }
}

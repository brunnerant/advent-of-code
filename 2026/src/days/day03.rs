use std::{collections::HashSet, str::FromStr};

use crate::Problem;

pub struct Day03 {
    tree_positions: HashSet<(usize, usize)>,
    width: usize,
    height: usize,
}

impl FromStr for Day03 {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut tree_positions = HashSet::new();
        let mut width = None;
        let mut height = 0;
        for (y, line) in input.lines().enumerate() {
            if let Some(w) = width
                && w != line.len()
            {
                return Err(format!("Lines with different lengths"));
            }
            width = Some(line.len());
            height += 1;
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    tree_positions.insert((x, y));
                } else if c != '.' {
                    return Err(format!("Invalid character '{}'", c));
                }
            }
        }
        let width = width.unwrap_or_default();
        Ok(Self {
            tree_positions,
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
        for row in rows.iter_mut() {
            row.sort_unstable();
        }
        for col in cols.iter_mut() {
            col.sort_unstable();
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
                        if self.tree_positions.contains(&(row[i], col[j])) {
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
        0
    }
}

#[cfg(test)]
mod tests {
    use super::Day03;
    use crate::Problem;

    fn part1(input: &str) -> usize {
        input.parse::<Day03>().unwrap().part1()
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
    fn test_part2() {}
}

use std::{collections::HashMap, fmt::Display, str::FromStr};

use itertools::{Itertools, iproduct};

use crate::{Problem, grid::Grid};

pub struct Day06 {
    pub adj: HashMap<usize, Vec<usize>>,
    pub cells: [(isize, isize); 3],
    pub query: usize,
}

impl FromStr for Day06 {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut adj = HashMap::<usize, Vec<usize>>::new();
        for line in input.lines() {
            let (a, others) = line
                .split_once("-")
                .ok_or(format!("expected dash in line but got: '{line}'"))?;
            let a = a.parse().map_err(|_| format!("invalid number: '{a}'"))?;
            for b in others.split(",") {
                let b = b.parse().map_err(|_| format!("invalid number: '{b}'"))?;
                adj.entry(a).or_default().push(b);
                adj.entry(b).or_default().push(a);
            }
        }
        Ok(Self {
            adj,
            cells: [(47, 30), (29, 59), (56, 35)],
            query: 2026,
        })
    }
}

impl Day06 {
    fn side(&self, mut prev: usize, mut curr: usize) -> Vec<usize> {
        let mut side = vec![curr];
        loop {
            let next = self.adj[&curr]
                .iter()
                .copied()
                .filter(|&x| self.adj[&x].len() < 4 && x != prev)
                .exactly_one()
                .unwrap();
            side.push(next);
            prev = curr;
            curr = next;
            if self.adj[&curr].len() == 2 {
                return side;
            }
        }
    }

    fn first_side(&self, corner: usize) -> Vec<usize> {
        let prev = self.adj[&corner][0];
        self.side(prev, corner)
    }

    fn next_side(&self, side: &[usize]) -> Vec<usize> {
        let (corner, prev) = side.iter().copied().rev().take(2).collect_tuple().unwrap();
        self.side(prev, corner)
    }

    fn line(&self, mut curr: usize, prev_line: impl IntoIterator<Item = usize>) -> Vec<usize> {
        let mut line = vec![];
        let mut prev = curr;
        let mut prev_line = prev_line.into_iter().tuple_windows();
        loop {
            let (above_curr, above_next) = prev_line.next().unwrap();
            let Ok(next) = self.adj[&curr]
                .iter()
                .copied()
                .filter(|&x| {
                    self.adj[&x].len() == 4
                        && x != prev
                        && x != above_curr
                        && self.adj[&x].iter().find(|&&x| x == above_next).is_some()
                })
                .exactly_one()
            else {
                return line;
            };
            line.push(next);
            prev = curr;
            curr = next;
        }
    }

    fn set_line(
        grid: &mut Grid<usize>,
        (mut x, mut y): (usize, usize),
        vertical: bool,
        elems: impl IntoIterator<Item = usize>,
    ) {
        let (dx, dy) = if vertical { (0, 1) } else { (1, 0) };
        for elem in elems {
            *grid.get_mut(x, y).unwrap() = elem;
            x += dx;
            y += dy;
        }
    }

    pub fn to_grid(&self) -> Grid<usize> {
        let corners: [usize; 4] = self
            .adj
            .iter()
            .filter_map(|(&id, neighbours)| (neighbours.len() == 2).then_some(id))
            .collect_array()
            .unwrap();

        let mut sides: [Vec<usize>; 4] = [const { Vec::new() }; 4];
        sides[0] = self.first_side(corners[0]);
        for i in 1..4 {
            sides[i] = self.next_side(&sides[i - 1]);
        }

        assert_eq!(sides[0].len(), sides[2].len());
        assert_eq!(sides[1].len(), sides[3].len());
        assert!(sides.iter().map(|s| s[0]).all_unique());

        let w = sides[0].len();
        let h = sides[1].len();
        let mut grid = Grid::constant(w, h, 0);
        Self::set_line(&mut grid, (0, 0), false, sides[0].iter().copied());
        Self::set_line(&mut grid, (w - 1, 0), true, sides[1].iter().copied());
        Self::set_line(&mut grid, (0, h - 1), false, sides[2].iter().rev().copied());
        Self::set_line(&mut grid, (0, 0), true, sides[3].iter().rev().copied());

        for y in 1..grid.height - 1 {
            let line = self.line(
                *grid.get(0, y).unwrap(),
                (0..grid.width).map(|x| *grid.get(x, y - 1).unwrap()),
            );
            assert_eq!(line.len(), grid.width - 2);
            Self::set_line(&mut grid, (1, y), false, line);
        }

        grid
    }
}

#[derive(PartialEq, Eq, Debug)]
pub struct Pair(isize, isize);

impl Display for Pair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

struct Ori {
    flip_x: bool,
    flip_y: bool,
    swap_xy: bool,
    offset: (isize, isize),
}

impl Ori {
    pub fn new(
        flip_x: bool,
        flip_y: bool,
        swap_xy: bool,
        in_pos: (isize, isize),
        out_pos: (isize, isize),
    ) -> Self {
        let mut result = Self {
            flip_x,
            flip_y,
            swap_xy,
            offset: (0, 0),
        };
        let actual = result.map(in_pos);
        result.offset.0 = out_pos.0 - actual.0;
        result.offset.1 = out_pos.1 - actual.1;
        result
    }

    pub fn all(in_pos: (isize, isize), out_pos: (isize, isize)) -> impl Iterator<Item = Self> {
        let iter = [false, true].into_iter();
        iproduct!(iter.clone(), iter.clone(), iter).map(move |(flip_x, flip_y, swap_xy)| {
            Self::new(flip_x, flip_y, swap_xy, in_pos, out_pos)
        })
    }

    pub fn map(&self, (mut x, mut y): (isize, isize)) -> (isize, isize) {
        if self.swap_xy {
            (x, y) = (y, x);
        }
        if self.flip_x {
            x = -x;
        }
        if self.flip_y {
            y = -y;
        }
        x += self.offset.0;
        y += self.offset.1;
        (x, y)
    }
}

impl Problem<usize, Pair> for Day06 {
    fn part1(&self) -> usize {
        let grid = self.to_grid();
        assert_eq!(grid.width % 2, 1);
        assert_eq!(grid.height % 2, 1);
        *grid.get(grid.width / 2, grid.height / 2).unwrap()
    }

    fn part2(&self) -> Pair {
        let grid = self.to_grid();
        let mut pos = [(0, 0); 4];
        for (x, y) in grid.positions() {
            let id = *grid.get(x, y).unwrap();
            if (1..=3).contains(&id) {
                pos[id - 1] = (x as isize, y as isize);
            }
            if id == self.query {
                pos[3] = (x as isize, y as isize);
            }
        }

        let ori = Ori::all(pos[0], self.cells[0])
            .find(|ori| (0..3).all(|i| ori.map(pos[i]) == self.cells[i]))
            .unwrap();
        let (x, y) = ori.map(pos[3]);
        Pair(x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::Day06;
    use crate::{Problem, days::day06::Pair};

    fn part1(input: &str) -> usize {
        input.parse::<Day06>().unwrap().part1()
    }

    fn part2(input: &str) -> Pair {
        let mut problem = input.parse::<Day06>().unwrap();
        problem.cells = [(11, 20), (10, 22), (12, 20)];
        problem.query = 7;
        problem.part2()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3"), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3"),
            Pair(12, 22)
        );
    }
}

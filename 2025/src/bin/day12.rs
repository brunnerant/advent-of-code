use aoc2025::grid::Grid;
use itertools::Itertools;
use regex::Regex;

struct Tree {
    width: usize,
    height: usize,
    shapes: Vec<usize>,
}

struct Problem {
    shapes: Vec<Grid<bool>>,
    trees: Vec<Tree>,
}

impl Problem {
    pub fn parse(input: &str) -> Self {
        let mut non_empty_lines = input.lines().filter(|l| !l.trim().is_empty());
        let tree_header = Regex::new(r"^\d+x\d+:").unwrap();
        let shapes = non_empty_lines
            .take_while_ref(|l| !tree_header.is_match(l))
            .chunks(4)
            .into_iter()
            .map(|c| {
                let mut grid = Grid::fill_with_elem(3, 3, false);
                for (y, row) in c.skip(1).enumerate() {
                    for (x, elem) in row.chars().take(3).enumerate() {
                        grid[(x, y)] = elem == '#';
                    }
                }
                grid
            })
            .collect();

        let trees = non_empty_lines
            .map(|l| {
                let (size, shapes) = l.split(": ").collect_tuple().unwrap();
                let [width, height] = size
                    .split("x")
                    .collect_array()
                    .unwrap()
                    .map(|x| x.parse::<usize>().unwrap());
                let shapes = shapes
                    .split(" ")
                    .map(|s| s.parse::<usize>().unwrap())
                    .collect();
                Tree {
                    width,
                    height,
                    shapes,
                }
            })
            .collect();

        Self { shapes, trees }
    }
}

fn part1(problem: &Problem) -> usize {
    let mut known_possible = 0;
    let mut unknown = 0;
    let shape_area: Vec<usize> = problem
        .shapes
        .iter()
        .map(|g| g.positions().filter(|&(x, y)| g[(x, y)]).count())
        .collect();
    for tree in &problem.trees {
        let max_area = tree.width * tree.height;
        let max_shapes = (tree.width / 3) * (tree.height / 3);
        let num_shapes: usize = tree.shapes.iter().sum();
        let shape_area: usize = tree
            .shapes
            .iter()
            .enumerate()
            .map(|(i, &n)| n * shape_area[i])
            .sum();
        if num_shapes <= max_shapes {
            known_possible += 1;
        } else if shape_area <= max_area {
            unknown += 1;
        }
    }
    if unknown == 0 {
        known_possible
    } else {
        panic!("{} / {} tree are unknown", unknown, problem.trees.len());
    }
}

const INPUT: &str = include_str!("../../assets/day12.txt");

fn main() {
    let problem = Problem::parse(INPUT);
    println!("Day 12 - Part 1: {}", part1(&problem));
}

#[cfg(test)]
mod tests {
    use super::{Problem, part1};

    const INPUT: &str = include_str!("../../assets/day12small.txt");

    #[test]
    #[should_panic]
    fn test_part1() {
        let problem = Problem::parse(INPUT);
        assert_eq!(part1(&problem), 2);
    }
}

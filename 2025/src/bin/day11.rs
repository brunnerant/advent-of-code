use std::collections::{HashMap, HashSet};

use itertools::Itertools;

const INPUT: &str = include_str!("../../assets/day11.txt");

pub struct DiGraph {
    succ: Vec<HashSet<usize>>,
}

impl DiGraph {
    pub fn new(num_nodes: usize) -> Self {
        Self {
            succ: vec![HashSet::new(); num_nodes],
        }
    }

    pub fn num_nodes(&self) -> usize {
        self.succ.len()
    }

    pub fn add_edge(&mut self, a: usize, b: usize) {
        self.succ[a].insert(b);
    }

    pub fn succ(&self, a: usize) -> impl Iterator<Item = usize> {
        self.succ[a].iter().copied()
    }

    pub fn pred(&self, a: usize) -> impl Iterator<Item = usize> {
        self.succ[a].iter().copied()
    }

    pub fn topo(&self) -> Option<Vec<usize>> {
        fn dfs(
            g: &DiGraph,
            n: usize,
            visited: &mut HashMap<usize, bool>,
            result: &mut Vec<usize>,
        ) -> bool {
            if let Some(&v) = visited.get(&n) {
                return v;
            }
            visited.insert(n, false);
            if !g.succ(n).all(|m| dfs(g, m, visited, result)) {
                return false;
            }
            *visited.get_mut(&n).unwrap() = true;
            result.push(n);
            true
        }

        let mut visited = HashMap::new();
        let mut result = Vec::new();
        for i in 0..self.num_nodes() {
            if !dfs(self, i, &mut visited, &mut result) {
                return None;
            }
        }
        result.reverse();
        Some(result)
    }
}

fn parse<'a>(input: &'a str) -> (DiGraph, HashMap<&'a str, usize>) {
    let mut node_idx = HashMap::new();
    let mut idx = |id: &'a str| {
        let next_id = node_idx.len();
        *node_idx.entry(id).or_insert(next_id)
    };

    let mut edges = Vec::new();
    for l in input.lines() {
        let (frm, to) = l.split(": ").collect_tuple().unwrap();
        let a = idx(frm);
        for b in to.split(' ') {
            edges.push((a, idx(b)));
        }
    }

    let mut result = DiGraph::new(node_idx.len());
    for (a, b) in edges {
        result.add_edge(a, b);
    }
    (result, node_idx)
}

fn part1(graph: &DiGraph, node_idx: &HashMap<&str, usize>) -> usize {
    let mut num_paths = vec![0; graph.num_nodes()];
    num_paths[node_idx["you"]] = 1;
    for a in graph.topo().unwrap().into_iter() {
        for b in graph.succ(a) {
            num_paths[b] += num_paths[a];
        }
    }
    num_paths[node_idx["out"]]
}

#[derive(Default, Clone)]
struct Paths {
    none: usize,
    fft: usize,
    dac: usize,
    dac_fft: usize,
    fft_dac: usize,
}

impl Paths {
    fn append_node(&self, n: usize, fft_idx: usize, dac_idx: usize) -> Self {
        if n == fft_idx {
            Self {
                none: 0,
                fft: self.none,
                dac: 0,
                dac_fft: self.dac,
                fft_dac: 0,
            }
        } else if n == dac_idx {
            Self {
                none: 0,
                fft: 0,
                dac: self.none,
                dac_fft: 0,
                fft_dac: self.fft,
            }
        } else {
            self.clone()
        }
    }
}

impl std::ops::Add for Paths {
    type Output = Paths;

    fn add(mut self, rhs: Self) -> Self::Output {
        self += rhs;
        self
    }
}

impl std::ops::AddAssign for Paths {
    fn add_assign(&mut self, rhs: Self) {
        self.none += rhs.none;
        self.fft += rhs.fft;
        self.dac += rhs.dac;
        self.dac_fft += rhs.dac_fft;
        self.fft_dac += rhs.fft_dac;
    }
}

fn part2(graph: &DiGraph, node_idx: &HashMap<&str, usize>) -> usize {
    let mut num_paths = vec![Paths::default(); graph.num_nodes()];
    num_paths[node_idx["svr"]].none = 1;
    let fft_idx = node_idx["fft"];
    let dac_idx = node_idx["dac"];
    for a in graph.topo().unwrap().into_iter() {
        for b in graph.succ(a) {
            let new_path = num_paths[a].append_node(b, fft_idx, dac_idx);
            num_paths[b] += new_path;
        }
    }
    let paths = &num_paths[node_idx["out"]];
    paths.dac_fft + paths.fft_dac
}

pub fn main() {
    let (graph, node_idx) = parse(INPUT);
    println!("Day 01 - Part 1: {}", part1(&graph, &node_idx));
    println!("Day 01 - Part 2: {}", part2(&graph, &node_idx));
}

#[cfg(test)]
mod tests {
    use crate::{parse, part1, part2};

    #[test]
    fn test_part1() {
        let (graph, node_idx) = parse(
            "aaa: you hhh\nyou: bbb ccc\nbbb: ddd eee\nccc: ddd eee fff\nddd: ggg\neee: out\nfff: out\nggg: out\nhhh: ccc fff iii\niii: out",
        );
        assert_eq!(part1(&graph, &node_idx), 5);
    }

    #[test]
    fn test_part2() {
        let (graph, node_idx) = parse(
            "svr: aaa bbb\naaa: fft\nfft: ccc\nbbb: tty\ntty: ccc\nccc: ddd eee\nddd: hub\nhub: fff\neee: dac\ndac: fff\nfff: ggg hhh\nggg: out\nhhh: out",
        );
        assert_eq!(part2(&graph, &node_idx), 2);
    }
}

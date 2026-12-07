use std::{
    collections::HashMap,
    ops::{Index, IndexMut},
};

pub struct Dag<N> {
    nodes: Vec<N>,
    succ: HashMap<usize, Vec<usize>>,
    pred: HashMap<usize, Vec<usize>>,
}

impl<N> Dag<N> {
    pub fn empty() -> Self {
        Self::from_nodes(Vec::new())
    }

    pub fn from_nodes(nodes: Vec<N>) -> Self {
        Self {
            nodes,
            succ: HashMap::new(),
            pred: HashMap::new(),
        }
    }

    pub fn from_edges(edges: impl IntoIterator<Item = (usize, usize)>) -> Self
    where
        N: Default,
    {
        let mut result = Self::empty();
        let mut num_nodes = 0;
        for (a, b) in edges {
            num_nodes = num_nodes.max(a).max(b);
            result.add_edge(a, b);
        }
        result.nodes.resize_with(num_nodes + 1, Default::default);
        result
    }

    pub fn node(&self, node: usize) -> Option<&N> {
        self.nodes.get(node)
    }

    pub fn node_mut(&mut self, node: usize) -> Option<&mut N> {
        self.nodes.get_mut(node)
    }

    pub fn add_edge(&mut self, from: usize, to: usize) {
        self.succ.entry(from).or_default().push(to);
        self.pred.entry(to).or_default().push(from);
    }

    pub fn succ(&self, node: usize) -> impl Iterator<Item = usize> {
        self.succ
            .get(&node)
            .into_iter()
            .flat_map(|s| s.iter().copied())
    }

    pub fn pred(&self, node: usize) -> impl Iterator<Item = usize> {
        self.pred
            .get(&node)
            .into_iter()
            .flat_map(|s| s.iter().copied())
    }

    pub fn topological_sort(&self) -> Option<Vec<usize>> {
        #[derive(Clone, Copy)]
        enum State {
            NotVisited,
            Visiting,
            Visited,
        }

        let mut order = Vec::with_capacity(self.nodes.len());
        let mut state = vec![State::NotVisited; self.nodes.len()];
        let mut stack: Vec<_> = (0..self.nodes.len()).collect();

        while let Some(node) = stack.pop() {
            match state[node] {
                State::NotVisited => {
                    stack.push(node);
                    state[node] = State::Visiting;
                    for succ in self.succ(node) {
                        match state[succ] {
                            State::NotVisited => stack.push(succ),
                            State::Visiting => return None, // cycle
                            _ => {}
                        }
                    }
                }
                State::Visiting => {
                    state[node] = State::Visited;
                    order.push(node);
                }
                _ => {}
            }
        }

        order.reverse();
        Some(order)
    }

    pub fn into_nodes(self) -> Vec<N> {
        self.nodes
    }
}

impl<N> Index<usize> for Dag<N> {
    type Output = N;

    fn index(&self, index: usize) -> &Self::Output {
        &self.nodes[index]
    }
}

impl<N> IndexMut<usize> for Dag<N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.nodes[index]
    }
}

#[cfg(test)]
mod tests {
    use super::Dag;

    #[test]
    fn topo_sort_no_cycle() {
        let dag = Dag::<()>::from_edges([(0, 1), (0, 2), (1, 3), (2, 3)]);
        let order = dag.topological_sort().unwrap();
        assert!(
            [vec![0, 1, 2, 3], vec![0, 2, 1, 3]]
                .into_iter()
                .any(|v| order == v)
        )
    }

    #[test]
    fn topo_sort_cycle() {
        let dag = Dag::<()>::from_edges([(0, 1), (1, 2), (2, 0)]);
        assert!(dag.topological_sort().is_none());
    }
}

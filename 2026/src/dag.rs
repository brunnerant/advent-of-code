use std::collections::HashMap;

pub struct Dag<N> {
    nodes: Vec<N>,
    succ: HashMap<usize, Vec<usize>>,
    pred: HashMap<usize, Vec<usize>>,
}

impl<N> Dag<N> {
    pub fn empty() -> Self {
        Self::with_nodes(Vec::new())
    }

    pub fn with_nodes(nodes: Vec<N>) -> Self {
        Self {
            nodes,
            succ: HashMap::new(),
            pred: HashMap::new(),
        }
    }

    pub fn node(&self, node: usize) -> Option<&N> {
        self.nodes.get(node)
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
                    order.push(node);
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
                State::Visiting => state[node] = State::Visited,
                _ => {}
            }
        }

        order.reverse();
        Some(order)
    }
}

#[cfg(test)]
mod tests {
    use super::Dag;

    #[test]
    fn topo_sort_no_cycle() {
        let mut dag = Dag::with_nodes(vec![(); 4]);
        dag.add_edge(0, 1);
        dag.add_edge(0, 2);
        dag.add_edge(1, 3);
        dag.add_edge(2, 3);
        let order = dag.topological_sort().unwrap();
        assert!(
            [vec![0, 1, 2, 3], vec![0, 2, 1, 3]]
                .into_iter()
                .any(|v| order == v)
        )
    }

    fn topo_sort_cycle() {
        let mut dag = Dag::with_nodes(vec![(); 3]);
        dag.add_edge(0, 1);
        dag.add_edge(1, 2);
        dag.add_edge(2, 3);
        assert!(dag.topological_sort().is_none());
    }
}

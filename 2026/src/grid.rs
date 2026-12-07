use itertools::Itertools;

pub struct Grid<T> {
    cells: Vec<T>,
    pub width: usize,
    pub height: usize,
}

impl<T> Grid<T> {
    pub fn constant(width: usize, height: usize, elem: T) -> Self
    where
        T: Clone,
    {
        Self {
            cells: vec![elem; width * height],
            width,
            height,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        (x < self.width && y < self.height).then(|| &self.cells[y * self.height + x])
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        (x < self.width && y < self.height).then(|| &mut self.cells[y * self.height + x])
    }

    pub fn positions(&self) -> impl Iterator<Item = (usize, usize)> {
        (0..self.height)
            .cartesian_product(0..self.width)
            .map(|(y, x)| (x, y))
    }
}

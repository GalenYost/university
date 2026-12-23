pub trait GraphBackend {
	fn vertex_count(&self) -> usize;
	fn edge_count(&self) -> usize;
	fn contains_edge(&self, u: usize, v: usize) -> bool;
	fn degree_unchecked(&self, u: usize) -> usize;
	fn for_each_neighbor<F: FnMut(usize)>(&self, u: usize, f: F);
	fn next_neighbor(&self, u: usize, cursor: usize) -> Option<(usize, usize)>;
}

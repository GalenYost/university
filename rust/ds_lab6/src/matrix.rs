use std::fmt;

use crate::algorithms::{self, BfsResult, ComponentTraversalResult, DfsResult, SpanningTreeResult};
use crate::backend::GraphBackend;
use crate::error::{Edge, GraphError, VertexIndex};
use crate::list::AdjacencyList;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdjacencyMatrix {
	pub(crate) data: Vec<Vec<u8>>,
	pub(crate) edge_count: usize,
}

impl Default for AdjacencyMatrix {
	fn default() -> Self {
		Self::empty()
	}
}

impl AdjacencyMatrix {
	pub fn empty() -> Self {
		Self {
			data: Vec::new(),
			edge_count: 0,
		}
	}

	pub fn new(vertex_count: usize) -> Self {
		Self {
			data: vec![vec![0; vertex_count]; vertex_count],
			edge_count: 0,
		}
	}

	pub fn from_lists(lists: &AdjacencyList) -> Result<Self, GraphError> {
		let n = lists.vertex_count();
		let mut matrix = Self::new(n);
		for (u, neighbors) in lists.as_slice().iter().enumerate() {
			for &v in neighbors {
				if u < v {
					matrix.add_edge(u, v)?;
				}
			}
		}
		Ok(matrix)
	}

	pub fn vertex_count(&self) -> usize {
		self.data.len()
	}

	pub fn edge_count(&self) -> usize {
		self.edge_count
	}

	pub fn rows(&self) -> &[Vec<u8>] {
		&self.data
	}

	pub fn row<V: VertexIndex>(&self, u: V) -> Result<&[u8], GraphError> {
		let idx = u.resolve(self.vertex_count())?;
		Ok(&self.data[idx])
	}

	pub fn add_vertex(&mut self) -> usize {
		let new_idx = self.data.len();
		for row in &mut self.data {
			row.push(0);
		}
		self.data.push(vec![0; new_idx + 1]);
		new_idx
	}

	pub fn remove_vertex<V: VertexIndex>(&mut self, v: V) -> Result<(), GraphError> {
		let idx = v.resolve(self.vertex_count())?;
		let deg = self.degree_unchecked(idx);
		self.edge_count -= deg;
		self.data.remove(idx);
		for row in &mut self.data {
			row.remove(idx);
		}
		Ok(())
	}

	pub fn resize(&mut self, new_vertex_count: usize) {
		while self.vertex_count() < new_vertex_count {
			self.add_vertex();
		}
		while self.vertex_count() > new_vertex_count {
			let last = self.vertex_count() - 1;
			let _ = self.remove_vertex(last);
		}
	}

	pub fn add_edge<U: VertexIndex, V: VertexIndex>(
		&mut self,
		u: U,
		v: V,
	) -> Result<(), GraphError> {
		let n = self.vertex_count();
		let u_idx = u.resolve(n)?;
		let v_idx = v.resolve(n)?;
		if u_idx == v_idx {
			return Err(GraphError::SelfLoop(u_idx));
		}
		if self.data[u_idx][v_idx] != 0 {
			return Err(GraphError::DuplicateEdge(u_idx, v_idx));
		}
		self.data[u_idx][v_idx] = 1;
		self.data[v_idx][u_idx] = 1;
		self.edge_count += 1;
		Ok(())
	}

	pub fn remove_edge<U: VertexIndex, V: VertexIndex>(
		&mut self,
		u: U,
		v: V,
	) -> Result<(), GraphError> {
		let n = self.vertex_count();
		let u_idx = u.resolve(n)?;
		let v_idx = v.resolve(n)?;
		if u_idx == v_idx || self.data[u_idx][v_idx] == 0 {
			return Err(GraphError::EdgeNotFound(u_idx, v_idx));
		}
		self.data[u_idx][v_idx] = 0;
		self.data[v_idx][u_idx] = 0;
		self.edge_count -= 1;
		Ok(())
	}

	pub fn has_edge<U: VertexIndex, V: VertexIndex>(&self, u: U, v: V) -> Result<bool, GraphError> {
		let n = self.vertex_count();
		let u_idx = u.resolve(n)?;
		let v_idx = v.resolve(n)?;
		Ok(self.data[u_idx][v_idx] != 0)
	}

	pub fn degree<V: VertexIndex>(&self, u: V) -> Result<usize, GraphError> {
		let idx = u.resolve(self.vertex_count())?;
		Ok(self.degree_unchecked(idx))
	}

	pub fn degrees(&self) -> Vec<usize> {
		(0..self.vertex_count())
			.map(|u| self.degree_unchecked(u))
			.collect()
	}

	pub fn ones_count(&self) -> usize {
		self.data
			.iter()
			.flat_map(|row| row.iter())
			.filter(|&&val| val == 1)
			.count()
	}

	pub fn edges(&self) -> Vec<Edge> {
		let n = self.vertex_count();
		let mut res = Vec::with_capacity(self.edge_count);
		for u in 0..n {
			for v in (u + 1)..n {
				if self.data[u][v] != 0 {
					res.push(Edge::new(u, v));
				}
			}
		}
		res
	}

	pub fn clear_edges(&mut self) {
		for row in &mut self.data {
			row.fill(0);
		}
		self.edge_count = 0;
	}

	pub fn clear(&mut self) {
		self.data.clear();
		self.edge_count = 0;
	}

	pub fn bfs<V: VertexIndex>(&self, start: V) -> Result<BfsResult, GraphError> {
		algorithms::bfs(self, start)
	}

	pub fn dfs<V: VertexIndex>(&self, start: V) -> Result<DfsResult, GraphError> {
		algorithms::dfs(self, start)
	}

	pub fn traverse_all_bfs(&self) -> ComponentTraversalResult {
		algorithms::traverse_all_bfs(self)
	}

	pub fn traverse_all_dfs(&self) -> ComponentTraversalResult {
		algorithms::traverse_all_dfs(self)
	}

	pub fn spanning_tree_bfs<V: VertexIndex>(
		&self,
		start: V,
	) -> Result<SpanningTreeResult, GraphError> {
		algorithms::spanning_tree_bfs(self, start)
	}

	pub fn spanning_tree_dfs<V: VertexIndex>(
		&self,
		start: V,
	) -> Result<SpanningTreeResult, GraphError> {
		algorithms::spanning_tree_dfs(self, start)
	}

	pub fn spanning_forest_bfs(&self) -> SpanningTreeResult {
		algorithms::spanning_forest_bfs(self)
	}

	pub fn spanning_forest_dfs(&self) -> SpanningTreeResult {
		algorithms::spanning_forest_dfs(self)
	}
}

impl GraphBackend for AdjacencyMatrix {
	fn vertex_count(&self) -> usize {
		self.data.len()
	}

	fn edge_count(&self) -> usize {
		self.edge_count
	}

	fn contains_edge(&self, u: usize, v: usize) -> bool {
		u < self.data.len() && v < self.data.len() && self.data[u][v] != 0
	}

	fn degree_unchecked(&self, u: usize) -> usize {
		self.data[u].iter().filter(|&&val| val != 0).count()
	}

	fn for_each_neighbor<F: FnMut(usize)>(&self, u: usize, mut f: F) {
		for (v, &cell) in self.data[u].iter().enumerate() {
			if cell != 0 {
				f(v);
			}
		}
	}

	fn next_neighbor(&self, u: usize, cursor: usize) -> Option<(usize, usize)> {
		let row = &self.data[u];
		for (v, &cell) in row.iter().enumerate().skip(cursor) {
			if cell != 0 {
				return Some((v, v + 1));
			}
		}
		None
	}
}

impl fmt::Display for AdjacencyMatrix {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		if self.data.is_empty() {
			return writeln!(f, "(empty matrix)");
		}
		for (i, row) in self.data.iter().enumerate() {
			write!(f, "{}:", i)?;
			for &val in row {
				write!(f, " {}", val)?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

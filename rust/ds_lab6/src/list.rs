use std::fmt;

use crate::algorithms::{self, BfsResult, ComponentTraversalResult, DfsResult, SpanningTreeResult};
use crate::backend::GraphBackend;
use crate::error::{Edge, GraphError, VertexIndex};
use crate::matrix::AdjacencyMatrix;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdjacencyList {
	pub(crate) lists: Vec<Vec<usize>>,
	pub(crate) edge_count: usize,
}

impl Default for AdjacencyList {
	fn default() -> Self {
		Self::empty()
	}
}

impl AdjacencyList {
	pub fn empty() -> Self {
		Self {
			lists: Vec::new(),
			edge_count: 0,
		}
	}

	pub fn new(vertex_count: usize) -> Self {
		Self {
			lists: vec![Vec::new(); vertex_count],
			edge_count: 0,
		}
	}

	pub fn from_matrix(matrix: &AdjacencyMatrix) -> Result<Self, GraphError> {
		let n = matrix.vertex_count();
		let mut lists = Self::new(n);
		for (u, row) in matrix.rows().iter().enumerate() {
			for (v, &cell) in row.iter().enumerate().skip(u + 1) {
				if cell != 0 {
					lists.add_edge(u, v)?;
				}
			}
		}
		Ok(lists)
	}

	pub fn vertex_count(&self) -> usize {
		self.lists.len()
	}

	pub fn edge_count(&self) -> usize {
		self.edge_count
	}

	pub fn as_slice(&self) -> &[Vec<usize>] {
		&self.lists
	}

	pub fn neighbors<V: VertexIndex>(&self, u: V) -> Result<&[usize], GraphError> {
		let idx = u.resolve(self.vertex_count())?;
		Ok(&self.lists[idx])
	}

	pub fn add_vertex(&mut self) -> usize {
		let new_idx = self.lists.len();
		self.lists.push(Vec::new());
		new_idx
	}

	pub fn remove_vertex<V: VertexIndex>(&mut self, v: V) -> Result<(), GraphError> {
		let idx = v.resolve(self.vertex_count())?;
		let deg = self.lists[idx].len();
		self.edge_count -= deg;
		self.lists.remove(idx);
		for neighbors in &mut self.lists {
			if let Ok(pos) = neighbors.binary_search(&idx) {
				neighbors.remove(pos);
			}
			for neighbor in neighbors.iter_mut() {
				if *neighbor > idx {
					*neighbor -= 1;
				}
			}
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
		let pos_u = match self.lists[u_idx].binary_search(&v_idx) {
			Ok(_) => return Err(GraphError::DuplicateEdge(u_idx, v_idx)),
			Err(pos) => pos,
		};
		let pos_v = match self.lists[v_idx].binary_search(&u_idx) {
			Ok(_) => return Err(GraphError::DuplicateEdge(u_idx, v_idx)),
			Err(pos) => pos,
		};
		self.lists[u_idx].insert(pos_u, v_idx);
		self.lists[v_idx].insert(pos_v, u_idx);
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
		if u_idx == v_idx {
			return Err(GraphError::EdgeNotFound(u_idx, v_idx));
		}
		let pos_u = self.lists[u_idx]
			.binary_search(&v_idx)
			.map_err(|_| GraphError::EdgeNotFound(u_idx, v_idx))?;
		let pos_v = self.lists[v_idx]
			.binary_search(&u_idx)
			.map_err(|_| GraphError::EdgeNotFound(u_idx, v_idx))?;
		self.lists[u_idx].remove(pos_u);
		self.lists[v_idx].remove(pos_v);
		self.edge_count -= 1;
		Ok(())
	}

	pub fn has_edge<U: VertexIndex, V: VertexIndex>(&self, u: U, v: V) -> Result<bool, GraphError> {
		let n = self.vertex_count();
		let u_idx = u.resolve(n)?;
		let v_idx = v.resolve(n)?;
		Ok(self.lists[u_idx].binary_search(&v_idx).is_ok())
	}

	pub fn degree<V: VertexIndex>(&self, u: V) -> Result<usize, GraphError> {
		let idx = u.resolve(self.vertex_count())?;
		Ok(self.lists[idx].len())
	}

	pub fn degrees(&self) -> Vec<usize> {
		self.lists.iter().map(|l| l.len()).collect()
	}

	pub fn edges(&self) -> Vec<Edge> {
		let mut res = Vec::with_capacity(self.edge_count);
		for (u, neighbors) in self.lists.iter().enumerate() {
			for &v in neighbors {
				if u < v {
					res.push(Edge::new(u, v));
				}
			}
		}
		res
	}

	pub fn clear_edges(&mut self) {
		for neighbors in &mut self.lists {
			neighbors.clear();
		}
		self.edge_count = 0;
	}

	pub fn clear(&mut self) {
		self.lists.clear();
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

impl GraphBackend for AdjacencyList {
	fn vertex_count(&self) -> usize {
		self.lists.len()
	}

	fn edge_count(&self) -> usize {
		self.edge_count
	}

	fn contains_edge(&self, u: usize, v: usize) -> bool {
		u < self.lists.len() && self.lists[u].binary_search(&v).is_ok()
	}

	fn degree_unchecked(&self, u: usize) -> usize {
		self.lists[u].len()
	}

	fn for_each_neighbor<F: FnMut(usize)>(&self, u: usize, mut f: F) {
		for &v in &self.lists[u] {
			f(v);
		}
	}

	fn next_neighbor(&self, u: usize, cursor: usize) -> Option<(usize, usize)> {
		let neighbors = &self.lists[u];
		if cursor < neighbors.len() {
			Some((neighbors[cursor], cursor + 1))
		} else {
			None
		}
	}
}

impl fmt::Display for AdjacencyList {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		if self.lists.is_empty() {
			return writeln!(f, "(empty adjacency lists)");
		}
		for (i, neighbors) in self.lists.iter().enumerate() {
			if neighbors.is_empty() {
				writeln!(f, "{}: (empty)", i)?;
			} else {
				let joined = neighbors
					.iter()
					.map(|v| v.to_string())
					.collect::<Vec<_>>()
					.join(", ");
				writeln!(f, "{}: {}", i, joined)?;
			}
		}
		Ok(())
	}
}

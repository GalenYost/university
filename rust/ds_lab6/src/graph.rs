use std::fmt;

use crate::algorithms::{BfsResult, ComponentTraversalResult, DfsResult, SpanningTreeResult};
use crate::error::{Edge, GraphError, Representation, VertexIndex};
use crate::list::AdjacencyList;
use crate::matrix::AdjacencyMatrix;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepresentationComparison {
	pub bfs_matches: bool,
	pub dfs_matches: bool,
	pub bfs_spanning_matches: bool,
	pub dfs_spanning_matches: bool,
}

impl RepresentationComparison {
	pub fn all_match(&self) -> bool {
		self.bfs_matches
			&& self.dfs_matches
			&& self.bfs_spanning_matches
			&& self.dfs_spanning_matches
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph {
	matrix: AdjacencyMatrix,
	lists: AdjacencyList,
}

impl Default for Graph {
	fn default() -> Self {
		Self::empty()
	}
}

impl Graph {
	pub fn empty() -> Self {
		Self {
			matrix: AdjacencyMatrix::empty(),
			lists: AdjacencyList::empty(),
		}
	}

	pub fn new(vertex_count: usize) -> Self {
		Self {
			matrix: AdjacencyMatrix::new(vertex_count),
			lists: AdjacencyList::new(vertex_count),
		}
	}

	pub fn from_edges<U: VertexIndex, V: VertexIndex>(
		vertex_count: usize,
		edges: &[(U, V)],
	) -> Result<Self, GraphError> {
		let mut graph = Self::new(vertex_count);
		for &(u, v) in edges {
			graph.add_edge(u, v)?;
		}
		Ok(graph)
	}

	pub fn from_matrix(matrix: AdjacencyMatrix) -> Result<Self, GraphError> {
		let lists = AdjacencyList::from_matrix(&matrix)?;
		Ok(Self { matrix, lists })
	}

	pub fn from_lists(lists: AdjacencyList) -> Result<Self, GraphError> {
		let matrix = AdjacencyMatrix::from_lists(&lists)?;
		Ok(Self { matrix, lists })
	}

	pub fn vertex_count(&self) -> usize {
		self.lists.vertex_count()
	}

	pub fn edge_count(&self) -> usize {
		self.lists.edge_count()
	}

	pub fn matrix(&self) -> &AdjacencyMatrix {
		&self.matrix
	}

	pub fn lists(&self) -> &AdjacencyList {
		&self.lists
	}

	pub fn add_vertex(&mut self) -> usize {
		let idx_m = self.matrix.add_vertex();
		let idx_l = self.lists.add_vertex();
		debug_assert_eq!(idx_m, idx_l);
		idx_l
	}

	pub fn remove_vertex<V: VertexIndex>(&mut self, v: V) -> Result<(), GraphError> {
		let idx = v.resolve(self.vertex_count())?;
		self.matrix.remove_vertex(idx)?;
		self.lists.remove_vertex(idx)?;
		Ok(())
	}

	pub fn resize(&mut self, new_vertex_count: usize) {
		self.matrix.resize(new_vertex_count);
		self.lists.resize(new_vertex_count);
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
		if self.lists.has_edge(u_idx, v_idx)? {
			return Err(GraphError::DuplicateEdge(u_idx, v_idx));
		}
		self.matrix.add_edge(u_idx, v_idx)?;
		self.lists.add_edge(u_idx, v_idx)?;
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
		if u_idx == v_idx || !self.lists.has_edge(u_idx, v_idx)? {
			return Err(GraphError::EdgeNotFound(u_idx, v_idx));
		}
		self.matrix.remove_edge(u_idx, v_idx)?;
		self.lists.remove_edge(u_idx, v_idx)?;
		Ok(())
	}

	pub fn has_edge<U: VertexIndex, V: VertexIndex>(&self, u: U, v: V) -> Result<bool, GraphError> {
		self.lists.has_edge(u, v)
	}

	pub fn degree<V: VertexIndex>(&self, u: V) -> Result<usize, GraphError> {
		self.lists.degree(u)
	}

	pub fn degrees(&self) -> Vec<usize> {
		self.lists.degrees()
	}

	pub fn edges(&self) -> Vec<Edge> {
		self.lists.edges()
	}

	pub fn clear_edges(&mut self) {
		self.matrix.clear_edges();
		self.lists.clear_edges();
	}

	pub fn clear(&mut self) {
		self.matrix.clear();
		self.lists.clear();
	}

	pub fn bfs_on<V: VertexIndex>(
		&self,
		start: V,
		repr: Representation,
	) -> Result<BfsResult, GraphError> {
		match repr {
			Representation::Matrix => self.matrix.bfs(start),
			Representation::Lists => self.lists.bfs(start),
		}
	}

	pub fn bfs<V: VertexIndex>(&self, start: V) -> Result<BfsResult, GraphError> {
		self.bfs_on(start, Representation::Lists)
	}

	pub fn dfs_on<V: VertexIndex>(
		&self,
		start: V,
		repr: Representation,
	) -> Result<DfsResult, GraphError> {
		match repr {
			Representation::Matrix => self.matrix.dfs(start),
			Representation::Lists => self.lists.dfs(start),
		}
	}

	pub fn dfs<V: VertexIndex>(&self, start: V) -> Result<DfsResult, GraphError> {
		self.dfs_on(start, Representation::Lists)
	}

	pub fn traverse_all_bfs_on(&self, repr: Representation) -> ComponentTraversalResult {
		match repr {
			Representation::Matrix => self.matrix.traverse_all_bfs(),
			Representation::Lists => self.lists.traverse_all_bfs(),
		}
	}

	pub fn traverse_all_bfs(&self) -> ComponentTraversalResult {
		self.traverse_all_bfs_on(Representation::Lists)
	}

	pub fn traverse_all_dfs_on(&self, repr: Representation) -> ComponentTraversalResult {
		match repr {
			Representation::Matrix => self.matrix.traverse_all_dfs(),
			Representation::Lists => self.lists.traverse_all_dfs(),
		}
	}

	pub fn traverse_all_dfs(&self) -> ComponentTraversalResult {
		self.traverse_all_dfs_on(Representation::Lists)
	}

	pub fn spanning_tree_bfs_on<V: VertexIndex>(
		&self,
		start: V,
		repr: Representation,
	) -> Result<SpanningTreeResult, GraphError> {
		match repr {
			Representation::Matrix => self.matrix.spanning_tree_bfs(start),
			Representation::Lists => self.lists.spanning_tree_bfs(start),
		}
	}

	pub fn spanning_tree_bfs<V: VertexIndex>(
		&self,
		start: V,
	) -> Result<SpanningTreeResult, GraphError> {
		self.spanning_tree_bfs_on(start, Representation::Lists)
	}

	pub fn spanning_tree_dfs_on<V: VertexIndex>(
		&self,
		start: V,
		repr: Representation,
	) -> Result<SpanningTreeResult, GraphError> {
		match repr {
			Representation::Matrix => self.matrix.spanning_tree_dfs(start),
			Representation::Lists => self.lists.spanning_tree_dfs(start),
		}
	}

	pub fn spanning_tree_dfs<V: VertexIndex>(
		&self,
		start: V,
	) -> Result<SpanningTreeResult, GraphError> {
		self.spanning_tree_dfs_on(start, Representation::Lists)
	}

	pub fn spanning_forest_bfs_on(&self, repr: Representation) -> SpanningTreeResult {
		match repr {
			Representation::Matrix => self.matrix.spanning_forest_bfs(),
			Representation::Lists => self.lists.spanning_forest_bfs(),
		}
	}

	pub fn spanning_forest_bfs(&self) -> SpanningTreeResult {
		self.spanning_forest_bfs_on(Representation::Lists)
	}

	pub fn spanning_forest_dfs_on(&self, repr: Representation) -> SpanningTreeResult {
		match repr {
			Representation::Matrix => self.matrix.spanning_forest_dfs(),
			Representation::Lists => self.lists.spanning_forest_dfs(),
		}
	}

	pub fn spanning_forest_dfs(&self) -> SpanningTreeResult {
		self.spanning_forest_dfs_on(Representation::Lists)
	}

	pub fn compare_representations<V: VertexIndex>(
		&self,
		start: V,
	) -> Result<RepresentationComparison, GraphError> {
		let bfs_m = self.bfs_on(start, Representation::Matrix)?;
		let bfs_l = self.bfs_on(start, Representation::Lists)?;
		let dfs_m = self.dfs_on(start, Representation::Matrix)?;
		let dfs_l = self.dfs_on(start, Representation::Lists)?;
		let st_bfs_m = self.spanning_tree_bfs_on(start, Representation::Matrix)?;
		let st_bfs_l = self.spanning_tree_bfs_on(start, Representation::Lists)?;
		let st_dfs_m = self.spanning_tree_dfs_on(start, Representation::Matrix)?;
		let st_dfs_l = self.spanning_tree_dfs_on(start, Representation::Lists)?;

		Ok(RepresentationComparison {
			bfs_matches: bfs_m == bfs_l,
			dfs_matches: dfs_m == dfs_l,
			bfs_spanning_matches: st_bfs_m == st_bfs_l,
			dfs_spanning_matches: st_dfs_m == st_dfs_l,
		})
	}
}

impl fmt::Display for Graph {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		writeln!(
			f,
			"Graph (n = {}, m = {})",
			self.vertex_count(),
			self.edge_count()
		)?;
		writeln!(f, "--- Adjacency Lists ---")?;
		write!(f, "{}", self.lists)?;
		writeln!(f, "--- Adjacency Matrix ---")?;
		write!(f, "{}", self.matrix)
	}
}

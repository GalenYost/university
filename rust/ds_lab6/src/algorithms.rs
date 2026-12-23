use std::collections::VecDeque;
use std::fmt;

use crate::backend::GraphBackend;
use crate::error::{Edge, GraphError, VertexIndex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BfsResult {
	pub start: usize,
	pub order: Vec<usize>,
	pub distances: Vec<Option<usize>>,
	pub parents: Vec<Option<usize>>,
	pub tree_edges: Vec<Edge>,
}

impl fmt::Display for BfsResult {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let order_str = self
			.order
			.iter()
			.map(|v| v.to_string())
			.collect::<Vec<_>>()
			.join(", ");
		let dist_str = self
			.distances
			.iter()
			.map(|d| match d {
				Some(val) => val.to_string(),
				None => "-".to_string(),
			})
			.collect::<Vec<_>>()
			.join(", ");
		let parents_str = self
			.order
			.iter()
			.filter_map(|&v| self.parents[v].map(|p| format!("{}<-{}", v, p)))
			.collect::<Vec<_>>()
			.join(", ");
		writeln!(f, "BFS from {}: [{}]", self.start, order_str)?;
		writeln!(f, "Distances: [{}]", dist_str)?;
		write!(
			f,
			"BFS tree parents: {}",
			if parents_str.is_empty() {
				"(none)"
			} else {
				&parents_str
			}
		)
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DfsResult {
	pub start: usize,
	pub entry_order: Vec<usize>,
	pub exit_order: Vec<usize>,
	pub parents: Vec<Option<usize>>,
	pub tree_edges: Vec<Edge>,
}

impl fmt::Display for DfsResult {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let entry_str = self
			.entry_order
			.iter()
			.map(|v| v.to_string())
			.collect::<Vec<_>>()
			.join(", ");
		let exit_str = self
			.exit_order
			.iter()
			.map(|v| v.to_string())
			.collect::<Vec<_>>()
			.join(", ");
		let parents_str = self
			.entry_order
			.iter()
			.filter_map(|&v| self.parents[v].map(|p| format!("{}<-{}", v, p)))
			.collect::<Vec<_>>()
			.join(", ");
		writeln!(f, "DFS entry order from {}: [{}]", self.start, entry_str)?;
		writeln!(f, "DFS exit order from {}:  [{}]", self.start, exit_str)?;
		write!(
			f,
			"DFS tree parents: {}",
			if parents_str.is_empty() {
				"(none)"
			} else {
				&parents_str
			}
		)
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentTraversalResult {
	pub order: Vec<usize>,
	pub components: Vec<Vec<usize>>,
	pub component_count: usize,
}

impl fmt::Display for ComponentTraversalResult {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let order_str = self
			.order
			.iter()
			.map(|v| v.to_string())
			.collect::<Vec<_>>()
			.join(", ");
		writeln!(
			f,
			"Components: {}, Visit order: [{}]",
			self.component_count, order_str
		)?;
		for (idx, comp) in self.components.iter().enumerate() {
			let comp_str = comp
				.iter()
				.map(|v| v.to_string())
				.collect::<Vec<_>>()
				.join(", ");
			writeln!(f, "  Component #{}: {{{}}}", idx + 1, comp_str)?;
		}
		Ok(())
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanningTreeResult {
	pub edges: Vec<Edge>,
	pub visit_order: Vec<usize>,
	pub parents: Vec<Option<usize>>,
	pub component_count: usize,
	pub vertex_count: usize,
}

impl fmt::Display for SpanningTreeResult {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let edges_str = if self.edges.is_empty() {
			"(none)".to_string()
		} else {
			self.edges
				.iter()
				.map(|e| e.to_string())
				.collect::<Vec<_>>()
				.join(", ")
		};
		write!(
			f,
			"Spanning edges ({}, components = {}): {}",
			self.edges.len(),
			self.component_count,
			edges_str
		)
	}
}

fn bfs_component<B: GraphBackend>(
	backend: &B,
	root: usize,
	visited: &mut [bool],
	distances: &mut [Option<usize>],
	parents: &mut [Option<usize>],
	order: &mut Vec<usize>,
	tree_edges: &mut Vec<Edge>,
) {
	let mut queue = VecDeque::new();
	visited[root] = true;
	distances[root] = Some(0);
	queue.push_back(root);

	while let Some(u) = queue.pop_front() {
		order.push(u);
		let u_dist = distances[u].unwrap_or(0);
		backend.for_each_neighbor(u, |v| {
			if !visited[v] {
				visited[v] = true;
				distances[v] = Some(u_dist + 1);
				parents[v] = Some(u);
				tree_edges.push(Edge::new(u, v));
				queue.push_back(v);
			}
		});
	}
}

fn dfs_component<B: GraphBackend>(
	backend: &B,
	root: usize,
	visited: &mut [bool],
	parents: &mut [Option<usize>],
	entry_order: &mut Vec<usize>,
	exit_order: &mut Vec<usize>,
	tree_edges: &mut Vec<Edge>,
) {
	let mut stack: Vec<(usize, usize)> = Vec::new();
	visited[root] = true;
	entry_order.push(root);
	stack.push((root, 0));

	while let Some((u, cursor)) = stack.last_mut() {
		let current_u = *u;
		let current_cursor = *cursor;
		match backend.next_neighbor(current_u, current_cursor) {
			Some((v, next_cursor)) => {
				*cursor = next_cursor;
				if !visited[v] {
					visited[v] = true;
					parents[v] = Some(current_u);
					entry_order.push(v);
					tree_edges.push(Edge::new(current_u, v));
					stack.push((v, 0));
				}
			}
			None => {
				exit_order.push(current_u);
				stack.pop();
			}
		}
	}
}

pub fn bfs<B: GraphBackend, V: VertexIndex>(
	backend: &B,
	start: V,
) -> Result<BfsResult, GraphError> {
	let n = backend.vertex_count();
	let start_idx = start.resolve(n)?;

	let mut visited = vec![false; n];
	let mut distances = vec![None; n];
	let mut parents = vec![None; n];
	let mut order = Vec::new();
	let mut tree_edges = Vec::new();

	bfs_component(
		backend,
		start_idx,
		&mut visited,
		&mut distances,
		&mut parents,
		&mut order,
		&mut tree_edges,
	);

	Ok(BfsResult {
		start: start_idx,
		order,
		distances,
		parents,
		tree_edges,
	})
}

pub fn dfs<B: GraphBackend, V: VertexIndex>(
	backend: &B,
	start: V,
) -> Result<DfsResult, GraphError> {
	let n = backend.vertex_count();
	let start_idx = start.resolve(n)?;

	let mut visited = vec![false; n];
	let mut parents = vec![None; n];
	let mut entry_order = Vec::new();
	let mut exit_order = Vec::new();
	let mut tree_edges = Vec::new();

	dfs_component(
		backend,
		start_idx,
		&mut visited,
		&mut parents,
		&mut entry_order,
		&mut exit_order,
		&mut tree_edges,
	);

	Ok(DfsResult {
		start: start_idx,
		entry_order,
		exit_order,
		parents,
		tree_edges,
	})
}

pub fn traverse_all_bfs<B: GraphBackend>(backend: &B) -> ComponentTraversalResult {
	let n = backend.vertex_count();
	let mut visited = vec![false; n];
	let mut distances = vec![None; n];
	let mut parents = vec![None; n];
	let mut order = Vec::with_capacity(n);
	let mut components = Vec::new();
	let mut tree_edges = Vec::new();

	for root in 0..n {
		if !visited[root] {
			let start_len = order.len();
			bfs_component(
				backend,
				root,
				&mut visited,
				&mut distances,
				&mut parents,
				&mut order,
				&mut tree_edges,
			);
			components.push(order[start_len..].to_vec());
		}
	}

	let component_count = components.len();
	ComponentTraversalResult {
		order,
		components,
		component_count,
	}
}

pub fn traverse_all_dfs<B: GraphBackend>(backend: &B) -> ComponentTraversalResult {
	let n = backend.vertex_count();
	let mut visited = vec![false; n];
	let mut parents = vec![None; n];
	let mut order = Vec::with_capacity(n);
	let mut exit_order = Vec::with_capacity(n);
	let mut components = Vec::new();
	let mut tree_edges = Vec::new();

	for root in 0..n {
		if !visited[root] {
			let start_len = order.len();
			dfs_component(
				backend,
				root,
				&mut visited,
				&mut parents,
				&mut order,
				&mut exit_order,
				&mut tree_edges,
			);
			components.push(order[start_len..].to_vec());
		}
	}

	let component_count = components.len();
	ComponentTraversalResult {
		order,
		components,
		component_count,
	}
}

pub fn spanning_tree_bfs<B: GraphBackend, V: VertexIndex>(
	backend: &B,
	start: V,
) -> Result<SpanningTreeResult, GraphError> {
	let n = backend.vertex_count();
	let start_idx = start.resolve(n)?;

	let mut visited = vec![false; n];
	let mut distances = vec![None; n];
	let mut parents = vec![None; n];
	let mut visit_order = Vec::with_capacity(n);
	let mut edges = Vec::new();
	let mut component_count = 1;

	bfs_component(
		backend,
		start_idx,
		&mut visited,
		&mut distances,
		&mut parents,
		&mut visit_order,
		&mut edges,
	);

	for root in 0..n {
		if !visited[root] {
			component_count += 1;
			bfs_component(
				backend,
				root,
				&mut visited,
				&mut distances,
				&mut parents,
				&mut visit_order,
				&mut edges,
			);
		}
	}

	Ok(SpanningTreeResult {
		edges,
		visit_order,
		parents,
		component_count,
		vertex_count: n,
	})
}

pub fn spanning_tree_dfs<B: GraphBackend, V: VertexIndex>(
	backend: &B,
	start: V,
) -> Result<SpanningTreeResult, GraphError> {
	let n = backend.vertex_count();
	let start_idx = start.resolve(n)?;

	let mut visited = vec![false; n];
	let mut parents = vec![None; n];
	let mut visit_order = Vec::with_capacity(n);
	let mut exit_order = Vec::with_capacity(n);
	let mut edges = Vec::new();
	let mut component_count = 1;

	dfs_component(
		backend,
		start_idx,
		&mut visited,
		&mut parents,
		&mut visit_order,
		&mut exit_order,
		&mut edges,
	);

	for root in 0..n {
		if !visited[root] {
			component_count += 1;
			dfs_component(
				backend,
				root,
				&mut visited,
				&mut parents,
				&mut visit_order,
				&mut exit_order,
				&mut edges,
			);
		}
	}

	Ok(SpanningTreeResult {
		edges,
		visit_order,
		parents,
		component_count,
		vertex_count: n,
	})
}

pub fn spanning_forest_bfs<B: GraphBackend>(backend: &B) -> SpanningTreeResult {
	if backend.vertex_count() == 0 {
		return SpanningTreeResult {
			edges: Vec::new(),
			visit_order: Vec::new(),
			parents: Vec::new(),
			component_count: 0,
			vertex_count: 0,
		};
	}
	spanning_tree_bfs(backend, 0usize).expect("vertex 0 exists when vertex_count > 0")
}

pub fn spanning_forest_dfs<B: GraphBackend>(backend: &B) -> SpanningTreeResult {
	if backend.vertex_count() == 0 {
		return SpanningTreeResult {
			edges: Vec::new(),
			visit_order: Vec::new(),
			parents: Vec::new(),
			component_count: 0,
			vertex_count: 0,
		};
	}
	spanning_tree_dfs(backend, 0usize).expect("vertex 0 exists when vertex_count > 0")
}

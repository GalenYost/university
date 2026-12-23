use std::collections::HashSet;

use crate::algorithms::{self, SpanningTreeResult};
use crate::backend::GraphBackend;
use crate::error::{Edge, GraphError};
use crate::graph::Graph;
use crate::list::AdjacencyList;
use crate::matrix::AdjacencyMatrix;

pub fn validate_matrix_g1_g4(matrix: &AdjacencyMatrix) -> Result<(), GraphError> {
	let n = matrix.vertex_count();
	let rows = matrix.rows();

	for (i, row) in rows.iter().enumerate() {
		if row.len() != n {
			return Err(GraphError::InvariantViolation(format!(
				"G1: row {} has length {}, expected {}",
				i,
				row.len(),
				n
			)));
		}
		if row[i] != 0 {
			return Err(GraphError::InvariantViolation(format!(
				"G1: non-zero diagonal at ({}, {}) = {}",
				i, i, row[i]
			)));
		}
		for (j, &cell) in row.iter().enumerate() {
			if cell > 1 {
				return Err(GraphError::InvariantViolation(format!(
					"G1: invalid matrix value {} at ({}, {})",
					cell, i, j
				)));
			}
			if cell != rows[j][i] {
				return Err(GraphError::InvariantViolation(format!(
					"G1: matrix not symmetric at ({}, {}): {} != {}",
					i, j, cell, rows[j][i]
				)));
			}
		}
	}

	let m = matrix.edge_count();
	let degree_sum: usize = matrix.degrees().iter().sum();
	let ones = matrix.ones_count();

	if degree_sum != 2 * m {
		return Err(GraphError::InvariantViolation(format!(
			"G4: matrix degree sum {} != 2m ({})",
			degree_sum,
			2 * m
		)));
	}

	if ones != 2 * m {
		return Err(GraphError::InvariantViolation(format!(
			"G4: matrix ones count {} != 2m ({})",
			ones,
			2 * m
		)));
	}

	Ok(())
}

pub fn validate_lists_g2_g4(lists: &AdjacencyList) -> Result<(), GraphError> {
	let n = lists.vertex_count();
	let slice = lists.as_slice();

	for (i, neighbors) in slice.iter().enumerate() {
		for (k, &j) in neighbors.iter().enumerate() {
			if j >= n {
				return Err(GraphError::InvariantViolation(format!(
					"G2: out-of-range neighbor {} in list {}",
					j, i
				)));
			}
			if j == i {
				return Err(GraphError::InvariantViolation(format!(
					"G2: self-loop {} found in list {}",
					i, i
				)));
			}
			if k > 0 && neighbors[k - 1] >= j {
				return Err(GraphError::InvariantViolation(format!(
					"G2: list {} not strictly ascending or has duplicate around {}",
					i, j
				)));
			}
			if slice[j].binary_search(&i).is_err() {
				return Err(GraphError::InvariantViolation(format!(
					"G2: vertex {} is in list {}, but {} is missing from list {}",
					j, i, i, j
				)));
			}
		}
	}

	let m = lists.edge_count();
	let degree_sum: usize = lists.degrees().iter().sum();
	if degree_sum != 2 * m {
		return Err(GraphError::InvariantViolation(format!(
			"G4: lists degree sum {} != 2m ({})",
			degree_sum,
			2 * m
		)));
	}

	Ok(())
}

pub fn validate_graph_g1_g4(graph: &Graph) -> Result<(), GraphError> {
	validate_matrix_g1_g4(graph.matrix())?;
	validate_lists_g2_g4(graph.lists())?;

	let n_m = graph.matrix().vertex_count();
	let n_l = graph.lists().vertex_count();
	if n_m != n_l {
		return Err(GraphError::InvariantViolation(format!(
			"G3: vertex count mismatch between matrix ({}) and lists ({})",
			n_m, n_l
		)));
	}

	let m_m = graph.matrix().edge_count();
	let m_l = graph.lists().edge_count();
	if m_m != m_l {
		return Err(GraphError::InvariantViolation(format!(
			"G3: edge count mismatch between matrix ({}) and lists ({})",
			m_m, m_l
		)));
	}

	let rows = graph.matrix().rows();
	let lists = graph.lists().as_slice();
	for (i, row) in rows.iter().enumerate() {
		for (j, &cell) in row.iter().enumerate() {
			let in_matrix = cell == 1;
			let in_list = lists[i].binary_search(&j).is_ok();
			if in_matrix != in_list {
				return Err(GraphError::InvariantViolation(format!(
					"G3: mismatch at ({}, {}): matrix={} vs list={}",
					i, j, in_matrix, in_list
				)));
			}
		}
	}

	Ok(())
}

pub fn validate_spanning_t1_t2<B: GraphBackend>(
	backend: &B,
	spanning: &SpanningTreeResult,
) -> Result<(), GraphError> {
	let n = backend.vertex_count();
	if spanning.vertex_count != n {
		return Err(GraphError::InvariantViolation(format!(
			"T2: spanning vertex_count {} != graph vertex_count {}",
			spanning.vertex_count, n
		)));
	}

	let mut seen_edges: HashSet<Edge> = HashSet::with_capacity(spanning.edges.len());
	let mut forest = AdjacencyList::new(n);

	for &edge in &spanning.edges {
		if edge.u >= n || edge.v >= n || edge.u == edge.v {
			return Err(GraphError::InvariantViolation(format!(
				"T1: invalid spanning edge {}",
				edge
			)));
		}
		if !backend.contains_edge(edge.u, edge.v) {
			return Err(GraphError::InvariantViolation(format!(
				"T1: spanning edge {} does not exist in graph",
				edge
			)));
		}
		if !seen_edges.insert(edge) {
			return Err(GraphError::InvariantViolation(format!(
				"T1: duplicate spanning edge {}",
				edge
			)));
		}
		forest.add_edge(edge.u, edge.v)?;
	}

	let graph_components = algorithms::traverse_all_bfs(backend);
	let expected_c = graph_components.component_count;

	if spanning.component_count != expected_c {
		return Err(GraphError::InvariantViolation(format!(
			"T2: spanning component_count {} != actual component_count {}",
			spanning.component_count, expected_c
		)));
	}

	let expected_edges = n.saturating_sub(expected_c);
	if spanning.edges.len() != expected_edges {
		return Err(GraphError::InvariantViolation(format!(
			"T2: spanning edge count {} != n - c ({} - {} = {})",
			spanning.edges.len(),
			n,
			expected_c,
			expected_edges
		)));
	}

	let forest_components = forest.traverse_all_bfs();
	if forest_components.component_count != expected_c {
		return Err(GraphError::InvariantViolation(format!(
			"T2: spanning forest has {} components, expected {} (cycle or disconnected tree)",
			forest_components.component_count, expected_c
		)));
	}

	let normalize_partition = |mut parts: Vec<Vec<usize>>| -> Vec<Vec<usize>> {
		for comp in &mut parts {
			comp.sort_unstable();
		}
		parts.sort_unstable();
		parts
	};

	let graph_part = normalize_partition(graph_components.components);
	let forest_part = normalize_partition(forest_components.components);

	if graph_part != forest_part {
		return Err(GraphError::InvariantViolation(
			"T2: spanning forest reachability partition does not match graph components"
				.to_string(),
		));
	}

	Ok(())
}

pub fn validate_algorithm_t3<B, T, F>(backend: &B, run: F) -> Result<T, GraphError>
where
	B: Clone + PartialEq,
	T: PartialEq,
	F: Fn(&B) -> T,
{
	let snapshot = backend.clone();
	let first = run(backend);
	if *backend != snapshot {
		return Err(GraphError::InvariantViolation(
			"T3: graph changed after first algorithm execution".to_string(),
		));
	}
	let second = run(backend);
	if *backend != snapshot {
		return Err(GraphError::InvariantViolation(
			"T3: graph changed after second algorithm execution".to_string(),
		));
	}
	if first != second {
		return Err(GraphError::InvariantViolation(
			"T3: repeated algorithm execution produced a different result".to_string(),
		));
	}
	Ok(first)
}

impl AdjacencyMatrix {
	pub fn validate_invariants(&self) -> Result<(), GraphError> {
		validate_matrix_g1_g4(self)
	}

	pub fn validate_spanning_tree(&self, spanning: &SpanningTreeResult) -> Result<(), GraphError> {
		validate_spanning_t1_t2(self, spanning)
	}
}

impl AdjacencyList {
	pub fn validate_invariants(&self) -> Result<(), GraphError> {
		validate_lists_g2_g4(self)
	}

	pub fn validate_spanning_tree(&self, spanning: &SpanningTreeResult) -> Result<(), GraphError> {
		validate_spanning_t1_t2(self, spanning)
	}
}

impl Graph {
	pub fn validate_invariants(&self) -> Result<(), GraphError> {
		validate_graph_g1_g4(self)
	}

	pub fn validate_spanning_tree(&self, spanning: &SpanningTreeResult) -> Result<(), GraphError> {
		validate_spanning_t1_t2(self.lists(), spanning)?;
		validate_spanning_t1_t2(self.matrix(), spanning)
	}
}

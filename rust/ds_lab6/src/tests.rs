use std::mem::size_of;
use std::time::Instant;

use crate::algorithms::SpanningTreeResult;
use crate::cli::{parse_edge_pairs, parse_isize};
use crate::error::{Edge, GraphError, Representation};
use crate::graph::Graph;
use crate::list::AdjacencyList;
use crate::matrix::AdjacencyMatrix;
use crate::presets;
use crate::validation;

fn edge_list(pairs: &[(usize, usize)]) -> Vec<Edge> {
	pairs.iter().map(|&(u, v)| Edge::new(u, v)).collect()
}

#[test]
fn test_2_1_empty_graph() {
	let g = Graph::empty();
	assert_eq!(g.vertex_count(), 0);
	assert_eq!(g.edge_count(), 0);
	assert!(g.degrees().is_empty());
	assert!(g.edges().is_empty());
	assert!(g.matrix().rows().is_empty());
	assert!(g.lists().as_slice().is_empty());
	assert!(g.validate_invariants().is_ok());
}

#[test]
fn test_2_2_single_vertex_graph() {
	let g = Graph::new(1);
	assert_eq!(g.vertex_count(), 1);
	assert_eq!(g.edge_count(), 0);
	assert_eq!(g.matrix().rows(), &[vec![0u8]]);
	assert_eq!(g.lists().as_slice(), &[Vec::<usize>::new()]);
	assert_eq!(g.degrees(), vec![0]);
	assert!(g.validate_invariants().is_ok());
}

#[test]
fn test_2_3_graph_a_reference() {
	let a = presets::graph_a();
	assert_eq!(a.vertex_count(), 7);
	assert_eq!(a.edge_count(), 8);

	let expected_lists: Vec<Vec<usize>> = vec![
		vec![1, 2],
		vec![0, 3, 4],
		vec![0, 4],
		vec![1, 5],
		vec![1, 2, 5],
		vec![3, 4, 6],
		vec![5],
	];
	assert_eq!(a.lists().as_slice(), expected_lists.as_slice());

	let expected_matrix: Vec<Vec<u8>> = vec![
		vec![0, 1, 1, 0, 0, 0, 0],
		vec![1, 0, 0, 1, 1, 0, 0],
		vec![1, 0, 0, 0, 1, 0, 0],
		vec![0, 1, 0, 0, 0, 1, 0],
		vec![0, 1, 1, 0, 0, 1, 0],
		vec![0, 0, 0, 1, 1, 0, 1],
		vec![0, 0, 0, 0, 0, 1, 0],
	];
	assert_eq!(a.matrix().rows(), expected_matrix.as_slice());

	let degrees = a.degrees();
	assert_eq!(degrees, vec![2, 3, 2, 2, 3, 3, 1]);
	assert_eq!(degrees.iter().sum::<usize>(), 16);
	assert_eq!(a.matrix().ones_count(), 16);
	assert!(a.validate_invariants().is_ok());
}

#[test]
fn test_2_4_optional_graphs_a_to_e_invariants() {
	let a = presets::graph_a();
	let b = presets::graph_b();
	let c = presets::graph_c();
	let d = presets::graph_d();
	let e = presets::graph_e();

	assert_eq!(
		b.lists().as_slice(),
		&[
			vec![1, 2],
			vec![0, 2],
			vec![0, 1],
			vec![4],
			vec![3],
			vec![],
			vec![7],
			vec![6],
		]
	);
	assert_eq!(
		c.lists().as_slice(),
		&[vec![1, 2, 3], vec![0, 2, 3], vec![0, 1, 3], vec![0, 1, 2]]
	);
	assert_eq!(
		d.lists().as_slice(),
		&[vec![1], vec![0, 2], vec![1, 3], vec![2, 4], vec![3]]
	);
	assert_eq!(
		e.lists().as_slice(),
		&[vec![1, 4], vec![0, 2], vec![1, 3], vec![2, 4], vec![0, 3]]
	);

	for (g, expected_n, expected_m) in [(&a, 7, 8), (&b, 8, 5), (&c, 4, 6), (&d, 5, 4), (&e, 5, 5)]
	{
		assert_eq!(g.vertex_count(), expected_n);
		assert_eq!(g.edge_count(), expected_m);
		assert!(g.validate_invariants().is_ok());

		let rebuilt_from_matrix = Graph::from_matrix(g.matrix().clone()).unwrap();
		let rebuilt_from_lists = Graph::from_lists(g.lists().clone()).unwrap();
		assert_eq!(&rebuilt_from_matrix, g);
		assert_eq!(&rebuilt_from_lists, g);
	}
}

#[test]
fn test_2_5_reject_duplicate_edge() {
	let mut a = presets::graph_a();
	let res = a.add_edge(3, 1);
	assert_eq!(res, Err(GraphError::DuplicateEdge(3, 1)));
	assert_eq!(a.edge_count(), 8);
	assert_eq!(a.matrix().rows()[3][1], 1);
	assert_eq!(a.matrix().rows()[1][3], 1);
	assert_eq!(a.lists().neighbors(1).unwrap(), &[0, 3, 4]);
	assert_eq!(a.lists().neighbors(3).unwrap(), &[1, 5]);
	assert!(a.validate_invariants().is_ok());
}

#[test]
fn test_2_6_reject_self_loop() {
	let mut a = presets::graph_a();
	let res = a.add_edge(2, 2);
	assert_eq!(res, Err(GraphError::SelfLoop(2)));
	assert_eq!(a.edge_count(), 8);
	for i in 0..a.vertex_count() {
		assert_eq!(a.matrix().rows()[i][i], 0);
	}
	assert!(a.validate_invariants().is_ok());
}

#[test]
fn test_2_7_reject_nonexistent_vertices() {
	let mut a = presets::graph_a();
	let snapshot = a.clone();

	assert_eq!(a.add_edge(0, 7), Err(GraphError::InvalidVertex(7)));
	assert_eq!(a, snapshot);

	assert_eq!(a.add_edge(-1, 2), Err(GraphError::InvalidVertex(-1)));
	assert_eq!(a, snapshot);
	assert!(a.validate_invariants().is_ok());
}

#[test]
fn test_2_8_optional_graph_b_isolated_vertex_5() {
	let b = presets::graph_b();
	assert_eq!(b.matrix().row(5).unwrap(), &[0, 0, 0, 0, 0, 0, 0, 0]);
	assert!(b.lists().neighbors(5).unwrap().is_empty());
	assert_eq!(b.degree(5).unwrap(), 0);
	assert!(b.validate_invariants().is_ok());
}

#[test]
fn test_2_9_optional_complete_graph_100() {
	let k100 = presets::complete_graph(100);
	assert_eq!(k100.vertex_count(), 100);
	assert_eq!(k100.edge_count(), 4950);
	assert_eq!(k100.matrix().ones_count(), 9900);
	for u in 0..100 {
		assert_eq!(k100.lists().neighbors(u).unwrap().len(), 99);
		assert_eq!(k100.degree(u).unwrap(), 99);
	}
	assert!(k100.validate_invariants().is_ok());
}

#[test]
fn test_2_10_optional_add_edge_2_3_to_graph_a() {
	let mut a = presets::graph_a();
	assert!(a.add_edge(2, 3).is_ok());
	assert_eq!(a.edge_count(), 9);
	assert_eq!(a.degree(2).unwrap(), 3);
	assert_eq!(a.degree(3).unwrap(), 3);
	assert_eq!(a.matrix().rows()[2][3], 1);
	assert_eq!(a.matrix().rows()[3][2], 1);
	assert_eq!(a.lists().neighbors(2).unwrap(), &[0, 3, 4]);
	assert_eq!(a.lists().neighbors(3).unwrap(), &[1, 2, 5]);
	assert!(a.validate_invariants().is_ok());
}

#[test]
fn test_3_bfs_graph_a_from_0() {
	let a = presets::graph_a();
	let res0 = a.bfs(0).unwrap();
	assert_eq!(res0.order, vec![0, 1, 2, 3, 4, 5, 6]);
	assert_eq!(
		res0.distances,
		vec![
			Some(0),
			Some(1),
			Some(1),
			Some(2),
			Some(2),
			Some(3),
			Some(4)
		]
	);
	assert_eq!(
		res0.parents,
		vec![None, Some(0), Some(0), Some(1), Some(1), Some(3), Some(5)]
	);
}

#[test]
fn test_3_bfs_graph_a_from_6() {
	let a = presets::graph_a();
	let res6 = a.bfs(6).unwrap();
	assert_eq!(res6.order, vec![6, 5, 3, 4, 1, 2, 0]);
	assert_eq!(
		res6.distances,
		vec![
			Some(4),
			Some(3),
			Some(3),
			Some(2),
			Some(2),
			Some(1),
			Some(0)
		]
	);
}

#[test]
fn test_3_optional_bfs_graph_b_from_0() {
	let b = presets::graph_b();
	let res = b.bfs(0).unwrap();
	assert_eq!(res.order, vec![0, 1, 2]);
	assert_eq!(
		res.distances,
		vec![Some(0), Some(1), Some(1), None, None, None, None, None]
	);
}

#[test]
fn test_3_optional_bfs_graph_b_from_3() {
	let b = presets::graph_b();
	let res = b.bfs(3).unwrap();
	assert_eq!(res.order, vec![3, 4]);
	assert_eq!(
		res.distances,
		vec![None, None, None, Some(0), Some(1), None, None, None]
	);
}

#[test]
fn test_3_optional_bfs_graph_b_from_5() {
	let b = presets::graph_b();
	let res = b.bfs(5).unwrap();
	assert_eq!(res.order, vec![5]);
	assert_eq!(
		res.distances,
		vec![None, None, None, None, None, Some(0), None, None]
	);
}

#[test]
fn test_3_optional_bfs_graph_c_from_0() {
	let c = presets::graph_c();
	let res = c.bfs(0).unwrap();
	assert_eq!(res.order, vec![0, 1, 2, 3]);
	assert_eq!(res.distances, vec![Some(0), Some(1), Some(1), Some(1)]);
}

#[test]
fn test_3_optional_bfs_graph_d_from_2() {
	let d = presets::graph_d();
	let res = d.bfs(2).unwrap();
	assert_eq!(res.order, vec![2, 1, 3, 0, 4]);
	assert_eq!(
		res.distances,
		vec![Some(2), Some(1), Some(0), Some(1), Some(2)]
	);
}

#[test]
fn test_3_optional_bfs_graph_e_from_0() {
	let e = presets::graph_e();
	let res = e.bfs(0).unwrap();
	assert_eq!(res.order, vec![0, 1, 4, 2, 3]);
	assert_eq!(
		res.distances,
		vec![Some(0), Some(1), Some(2), Some(2), Some(1)]
	);
}

#[test]
fn test_4_dfs_graph_a_from_0() {
	let a = presets::graph_a();
	let res0 = a.dfs(0).unwrap();
	assert_eq!(res0.entry_order, vec![0, 1, 3, 5, 4, 2, 6]);
	assert_eq!(res0.exit_order, vec![2, 4, 6, 5, 3, 1, 0]);
	assert_eq!(
		res0.parents,
		vec![None, Some(0), Some(4), Some(1), Some(5), Some(3), Some(5)]
	);
}

#[test]
fn test_4_dfs_graph_a_from_6() {
	let a = presets::graph_a();
	let res6 = a.dfs(6).unwrap();
	assert_eq!(res6.entry_order, vec![6, 5, 3, 1, 0, 2, 4]);
}

#[test]
fn test_4_optional_dfs_graph_b_from_0() {
	let b = presets::graph_b();
	assert_eq!(b.dfs(0).unwrap().entry_order, vec![0, 1, 2]);
}

#[test]
fn test_4_optional_dfs_graph_b_from_3() {
	let b = presets::graph_b();
	assert_eq!(b.dfs(3).unwrap().entry_order, vec![3, 4]);
}

#[test]
fn test_4_optional_dfs_graph_b_from_5() {
	let b = presets::graph_b();
	assert_eq!(b.dfs(5).unwrap().entry_order, vec![5]);
}

#[test]
fn test_4_optional_dfs_graph_c_from_0() {
	let c = presets::graph_c();
	assert_eq!(c.dfs(0).unwrap().entry_order, vec![0, 1, 2, 3]);
}

#[test]
fn test_4_optional_dfs_graph_d_from_2() {
	let d = presets::graph_d();
	assert_eq!(d.dfs(2).unwrap().entry_order, vec![2, 1, 0, 3, 4]);
}

#[test]
fn test_4_optional_dfs_graph_e_from_0() {
	let e = presets::graph_e();
	assert_eq!(e.dfs(0).unwrap().entry_order, vec![0, 1, 2, 3, 4]);
}

#[test]
fn test_4_all_components_graph_b() {
	let b = presets::graph_b();
	let all_dfs = b.traverse_all_dfs();
	assert_eq!(all_dfs.order, vec![0, 1, 2, 3, 4, 5, 6, 7]);
	assert_eq!(all_dfs.component_count, 4);
	assert_eq!(
		all_dfs.components,
		vec![vec![0, 1, 2], vec![3, 4], vec![5], vec![6, 7]]
	);

	let all_bfs = b.traverse_all_bfs();
	assert_eq!(all_bfs.order, vec![0, 1, 2, 3, 4, 5, 6, 7]);
	assert_eq!(all_bfs.component_count, 4);
}

#[test]
fn test_5_spanning_tree_graph_a_and_5_1_invariants() {
	let a = presets::graph_a();
	let a_bfs = validation::validate_algorithm_t3(&a, |g| g.spanning_tree_bfs(0).unwrap()).unwrap();
	let a_dfs = validation::validate_algorithm_t3(&a, |g| g.spanning_tree_dfs(0).unwrap()).unwrap();

	assert_eq!(
		a_bfs.edges,
		edge_list(&[(0, 1), (0, 2), (1, 3), (1, 4), (3, 5), (5, 6)])
	);
	assert_eq!(
		a_dfs.edges,
		edge_list(&[(0, 1), (1, 3), (3, 5), (4, 5), (2, 4), (5, 6)])
	);
	assert!(a.validate_spanning_tree(&a_bfs).is_ok());
	assert!(a.validate_spanning_tree(&a_dfs).is_ok());
}

#[test]
fn test_5_optional_spanning_forest_graph_b() {
	let b = presets::graph_b();
	let b_bfs = b.spanning_tree_bfs(0).unwrap();
	let b_dfs = b.spanning_tree_dfs(0).unwrap();
	assert_eq!(b_bfs.edges, edge_list(&[(0, 1), (0, 2), (3, 4), (6, 7)]));
	assert_eq!(b_dfs.edges, edge_list(&[(0, 1), (1, 2), (3, 4), (6, 7)]));
	assert_eq!(b_bfs.edges.len(), 8 - 4);
	assert_eq!(b_dfs.edges.len(), 8 - 4);
}

#[test]
fn test_5_optional_spanning_tree_graph_c() {
	let c = presets::graph_c();
	assert_eq!(
		c.spanning_tree_bfs(0).unwrap().edges,
		edge_list(&[(0, 1), (0, 2), (0, 3)])
	);
	assert_eq!(
		c.spanning_tree_dfs(0).unwrap().edges,
		edge_list(&[(0, 1), (1, 2), (2, 3)])
	);
}

#[test]
fn test_5_optional_spanning_tree_graph_d() {
	let d = presets::graph_d();
	let d_edges = edge_list(&[(0, 1), (1, 2), (2, 3), (3, 4)]);
	assert_eq!(d.spanning_tree_bfs(0).unwrap().edges, d_edges);
	assert_eq!(d.spanning_tree_dfs(0).unwrap().edges, d_edges);
}

#[test]
fn test_5_optional_spanning_tree_graph_e() {
	let e = presets::graph_e();
	let e_bfs = e.spanning_tree_bfs(0).unwrap();
	let e_dfs = e.spanning_tree_dfs(0).unwrap();
	assert_eq!(e_bfs.edges, edge_list(&[(0, 1), (0, 4), (1, 2), (3, 4)]));
	assert!(!e_bfs.edges.contains(&Edge::new(2, 3)));
	assert_eq!(e_dfs.edges, edge_list(&[(0, 1), (1, 2), (2, 3), (3, 4)]));
	assert!(!e_dfs.edges.contains(&Edge::new(0, 4)));
}

#[test]
fn test_5_2_optional_invariants_t1_t3_for_b_to_e() {
	let graphs = [
		presets::graph_b(),
		presets::graph_c(),
		presets::graph_d(),
		presets::graph_e(),
	];
	for g in &graphs {
		let st_bfs =
			validation::validate_algorithm_t3(g, |gr| gr.spanning_tree_bfs(0).unwrap()).unwrap();
		assert!(g.validate_spanning_tree(&st_bfs).is_ok());

		let st_dfs =
			validation::validate_algorithm_t3(g, |gr| gr.spanning_tree_dfs(0).unwrap()).unwrap();
		assert!(g.validate_spanning_tree(&st_dfs).is_ok());
	}
}

#[test]
fn test_5_3_optional_graph_e_any_of_5_spanning_trees_valid() {
	let e = presets::graph_e();
	let all_e_edges = e.edges();
	assert_eq!(all_e_edges.len(), 5);
	for omitted_idx in 0..5 {
		let candidate_edges: Vec<Edge> = all_e_edges
			.iter()
			.enumerate()
			.filter(|&(idx, _)| idx != omitted_idx)
			.map(|(_, &edge)| edge)
			.collect();
		let candidate = SpanningTreeResult {
			edges: candidate_edges,
			visit_order: vec![0, 1, 2, 3, 4],
			parents: vec![None; 5],
			component_count: 1,
			vertex_count: 5,
		};
		assert!(e.validate_spanning_tree(&candidate).is_ok());
	}
}

#[test]
fn test_5_4_optional_complete_graph_100_spanning_tree() {
	let k100 = presets::complete_graph(100);
	let k100_bfs =
		validation::validate_algorithm_t3(&k100, |gr| gr.spanning_tree_bfs(0).unwrap()).unwrap();
	let k100_dfs =
		validation::validate_algorithm_t3(&k100, |gr| gr.spanning_tree_dfs(0).unwrap()).unwrap();
	assert_eq!(k100_bfs.edges.len(), 99);
	assert_eq!(k100_dfs.edges.len(), 99);
	assert!(k100.validate_spanning_tree(&k100_bfs).is_ok());
	assert!(k100.validate_spanning_tree(&k100_dfs).is_ok());
}

#[test]
fn test_5_5_optional_graph_a_spanning_omits_two_edges() {
	let a = presets::graph_a();
	for st in [
		a.spanning_tree_bfs(0).unwrap(),
		a.spanning_tree_dfs(0).unwrap(),
	] {
		assert_eq!(a.edge_count(), 8);
		assert_eq!(st.edges.len(), 6);
		let omitted_count = a
			.edges()
			.into_iter()
			.filter(|edge| !st.edges.contains(edge))
			.count();
		assert_eq!(omitted_count, 2);
	}
}

#[test]
fn test_6_1_invalid_start_vertices() {
	let a = presets::graph_a();
	let n = a.vertex_count();

	for repr in [Representation::Lists, Representation::Matrix] {
		assert_eq!(a.bfs_on(-1, repr), Err(GraphError::InvalidVertex(-1)));
		assert_eq!(a.dfs_on(-1, repr), Err(GraphError::InvalidVertex(-1)));
		assert_eq!(
			a.bfs_on(n, repr),
			Err(GraphError::InvalidVertex(n as isize))
		);
		assert_eq!(
			a.dfs_on(n, repr),
			Err(GraphError::InvalidVertex(n as isize))
		);
		assert_eq!(
			a.spanning_tree_bfs_on(-1, repr),
			Err(GraphError::InvalidVertex(-1))
		);
		assert_eq!(
			a.spanning_tree_dfs_on(n, repr),
			Err(GraphError::InvalidVertex(n as isize))
		);
	}
}

#[test]
fn test_6_2_empty_graph_algorithms() {
	let empty = Graph::empty();
	assert_eq!(empty.bfs(0), Err(GraphError::InvalidVertex(0)));
	assert_eq!(empty.dfs(0), Err(GraphError::InvalidVertex(0)));
	assert_eq!(
		empty.spanning_tree_bfs(0),
		Err(GraphError::InvalidVertex(0))
	);
	assert_eq!(
		empty.spanning_tree_dfs(0),
		Err(GraphError::InvalidVertex(0))
	);

	let all_bfs = empty.traverse_all_bfs();
	assert!(all_bfs.order.is_empty());
	assert_eq!(all_bfs.component_count, 0);

	let all_dfs = empty.traverse_all_dfs();
	assert!(all_dfs.order.is_empty());
	assert_eq!(all_dfs.component_count, 0);

	let forest_bfs =
		validation::validate_algorithm_t3(&empty, |g| g.spanning_forest_bfs()).unwrap();
	assert!(forest_bfs.edges.is_empty());
	assert_eq!(forest_bfs.component_count, 0);
	assert!(empty.validate_spanning_tree(&forest_bfs).is_ok());

	let forest_dfs =
		validation::validate_algorithm_t3(&empty, |g| g.spanning_forest_dfs()).unwrap();
	assert!(forest_dfs.edges.is_empty());
	assert_eq!(forest_dfs.component_count, 0);
	assert!(empty.validate_spanning_tree(&forest_dfs).is_ok());
}

#[test]
fn test_6_3_single_vertex_algorithms() {
	let single = Graph::new(1);
	let bfs_res = single.bfs(0).unwrap();
	let dfs_res = single.dfs(0).unwrap();
	let st_bfs = single.spanning_tree_bfs(0).unwrap();
	let st_dfs = single.spanning_tree_dfs(0).unwrap();

	assert_eq!(bfs_res.order, vec![0]);
	assert_eq!(bfs_res.distances, vec![Some(0)]);
	assert_eq!(dfs_res.entry_order, vec![0]);
	assert_eq!(dfs_res.exit_order, vec![0]);
	assert!(st_bfs.edges.is_empty());
	assert!(st_dfs.edges.is_empty());
	assert!(single.validate_spanning_tree(&st_bfs).is_ok());
	assert!(single.validate_spanning_tree(&st_dfs).is_ok());
}

#[test]
fn test_6_4_repeated_bfs_resets_visited() {
	let a = presets::graph_a();
	for repr in [Representation::Lists, Representation::Matrix] {
		let run1 = a.bfs_on(0, repr).unwrap();
		let run2 = a.bfs_on(0, repr).unwrap();
		let run3 = a.bfs_on(6, repr).unwrap();

		assert_eq!(run1, run2);
		assert_eq!(run1.order, vec![0, 1, 2, 3, 4, 5, 6]);
		assert_eq!(run3.order, vec![6, 5, 3, 4, 1, 2, 0]);
		assert_eq!(
			run3.distances,
			vec![
				Some(4),
				Some(3),
				Some(3),
				Some(2),
				Some(2),
				Some(1),
				Some(0)
			]
		);
	}
}

#[test]
fn test_6_5_optional_path_100000_vertices_in_lists() {
	let n = 100_000;
	let lists = presets::path_list(n);
	assert_eq!(lists.vertex_count(), n);
	assert_eq!(lists.edge_count(), n - 1);
	assert!(lists.validate_invariants().is_ok());

	let dfs_res = lists.dfs(0).unwrap();
	let expected_order: Vec<usize> = (0..n).collect();
	assert_eq!(dfs_res.entry_order, expected_order);

	let bfs_res = lists.bfs(0).unwrap();
	assert_eq!(bfs_res.order, expected_order);
	assert_eq!(bfs_res.distances[n - 1], Some(n - 1));

	let st = lists.spanning_tree_dfs(0).unwrap();
	assert_eq!(st.edges.len(), n - 1);
	assert!(lists.validate_spanning_tree(&st).is_ok());
}

#[test]
fn test_6_6_optional_star_100000_vertices_in_lists() {
	let n = 100_000;
	let lists = presets::star_list(n);
	assert_eq!(lists.vertex_count(), n);
	assert_eq!(lists.edge_count(), n - 1);
	assert!(lists.validate_invariants().is_ok());

	let bfs_res = lists.bfs(0).unwrap();
	assert_eq!(bfs_res.distances[0], Some(0));
	assert!(bfs_res.distances[1..].iter().all(|&d| d == Some(1)));

	let dfs_res = lists.dfs(0).unwrap();
	let expected_order: Vec<usize> = (0..n).collect();
	assert_eq!(dfs_res.entry_order, expected_order);
}

#[test]
fn test_6_7_optional_matrix_2000_vertices() {
	let n = 2_000;
	let start_time = Instant::now();
	let matrix = presets::path_matrix(n);
	let build_elapsed = start_time.elapsed();
	let approx_memory_bytes =
		n * n * size_of::<u8>() + n * size_of::<Vec<u8>>() + size_of::<usize>();

	assert_eq!(matrix.vertex_count(), n);
	assert_eq!(matrix.edge_count(), n - 1);
	assert!(approx_memory_bytes >= n * n);
	assert!(build_elapsed.as_secs() < 30);
	assert!(matrix.validate_invariants().is_ok());

	let bfs_res = matrix.bfs(0).unwrap();
	assert_eq!(bfs_res.order.len(), n);
	assert_eq!(bfs_res.distances[n - 1], Some(n - 1));

	let dfs_res = matrix.dfs(0).unwrap();
	assert_eq!(dfs_res.entry_order.len(), n);
	assert_eq!(dfs_res.entry_order[n - 1], n - 1);

	let st = matrix.spanning_tree_bfs(0).unwrap();
	assert_eq!(st.edges.len(), n - 1);
	assert!(matrix.validate_spanning_tree(&st).is_ok());
}

#[test]
fn test_6_8_optional_incremental_component_merging_on_graph_b() {
	let mut b = presets::graph_b();
	assert_eq!(b.traverse_all_dfs().component_count, 4);
	assert_eq!(b.edge_count(), 5);

	b.add_edge(2, 3).unwrap();
	assert!(b.validate_invariants().is_ok());
	assert_eq!(b.traverse_all_dfs().component_count, 3);
	assert_eq!(b.edge_count(), 6);

	b.add_edge(4, 5).unwrap();
	assert!(b.validate_invariants().is_ok());
	assert_eq!(b.traverse_all_dfs().component_count, 2);
	assert_eq!(b.edge_count(), 7);

	b.add_edge(5, 6).unwrap();
	assert!(b.validate_invariants().is_ok());
	assert_eq!(b.traverse_all_dfs().component_count, 1);
	assert_eq!(b.edge_count(), 8);

	let st_bfs = b.spanning_tree_bfs(0).unwrap();
	let st_dfs = b.spanning_tree_dfs(0).unwrap();
	assert_eq!(st_bfs.edges.len(), 7);
	assert_eq!(st_dfs.edges.len(), 7);
	assert!(b.validate_spanning_tree(&st_bfs).is_ok());
	assert!(b.validate_spanning_tree(&st_dfs).is_ok());
}

#[test]
fn test_7_compare_matrix_and_lists_graph_a() {
	let a = presets::graph_a();
	for start in [0, 6] {
		let cmp = a.compare_representations(start).unwrap();
		assert!(cmp.all_match());
	}
}

#[test]
fn test_7_optional_compare_matrix_and_lists_graphs_b_to_e_and_k100() {
	let cases: Vec<(Graph, Vec<usize>)> = vec![
		(presets::graph_b(), vec![0, 3, 5]),
		(presets::graph_c(), vec![0]),
		(presets::graph_d(), vec![0, 2]),
		(presets::graph_e(), vec![0]),
		(presets::complete_graph(100), vec![0]),
	];

	for (graph, starts) in cases {
		assert_eq!(
			graph.traverse_all_bfs_on(Representation::Matrix),
			graph.traverse_all_bfs_on(Representation::Lists)
		);
		assert_eq!(
			graph.traverse_all_dfs_on(Representation::Matrix),
			graph.traverse_all_dfs_on(Representation::Lists)
		);
		assert_eq!(
			graph.spanning_forest_bfs_on(Representation::Matrix),
			graph.spanning_forest_bfs_on(Representation::Lists)
		);
		assert_eq!(
			graph.spanning_forest_dfs_on(Representation::Matrix),
			graph.spanning_forest_dfs_on(Representation::Lists)
		);

		for start in starts {
			let cmp = graph.compare_representations(start).unwrap();
			assert!(cmp.all_match());
		}
	}
}

#[test]
fn test_dynamic_mutations_and_cli_parsing() {
	let mut g = Graph::empty();
	assert_eq!(g.add_vertex(), 0);
	assert_eq!(g.add_vertex(), 1);
	assert_eq!(g.add_vertex(), 2);
	assert_eq!(g.add_vertex(), 3);
	g.add_edge(0, 1).unwrap();
	g.add_edge(1, 2).unwrap();
	g.add_edge(2, 3).unwrap();
	g.add_edge(0, 3).unwrap();
	assert_eq!(g.edge_count(), 4);
	assert!(g.validate_invariants().is_ok());

	g.remove_edge(0, 3).unwrap();
	assert_eq!(g.edge_count(), 3);
	assert!(!g.has_edge(0, 3).unwrap());
	assert!(g.validate_invariants().is_ok());

	g.remove_vertex(1).unwrap();
	assert_eq!(g.vertex_count(), 3);
	assert_eq!(g.edge_count(), 1);
	assert!(g.has_edge(1, 2).unwrap());
	assert!(g.validate_invariants().is_ok());

	let mut m = AdjacencyMatrix::new(2);
	m.add_edge(0, 1).unwrap();
	let l = AdjacencyList::from_matrix(&m).unwrap();
	assert_eq!(l.edge_count(), 1);
	assert!(l.has_edge(0, 1).unwrap());

	assert_eq!(parse_isize("−1").unwrap(), -1);
	assert_eq!(
		parse_edge_pairs("0-1, 0-2 1-3").unwrap(),
		vec![(0, 1), (0, 2), (1, 3)]
	);
	assert_eq!(parse_edge_pairs("−1 2").unwrap(), vec![(-1, 2)]);
}

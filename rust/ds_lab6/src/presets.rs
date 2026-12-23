use crate::graph::Graph;
use crate::list::AdjacencyList;
use crate::matrix::AdjacencyMatrix;

pub fn graph_a() -> Graph {
	Graph::from_edges(
		7,
		&[
			(0, 1),
			(0, 2),
			(1, 3),
			(1, 4),
			(2, 4),
			(3, 5),
			(4, 5),
			(5, 6),
		],
	)
	.expect("valid preset graph A")
}

pub fn graph_b() -> Graph {
	Graph::from_edges(8, &[(0, 1), (0, 2), (1, 2), (3, 4), (6, 7)]).expect("valid preset graph B")
}

pub fn graph_c() -> Graph {
	Graph::from_edges(4, &[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)])
		.expect("valid preset graph C")
}

pub fn graph_d() -> Graph {
	Graph::from_edges(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]).expect("valid preset graph D")
}

pub fn graph_e() -> Graph {
	Graph::from_edges(5, &[(0, 1), (0, 4), (1, 2), (2, 3), (3, 4)]).expect("valid preset graph E")
}

pub fn complete_graph(n: usize) -> Graph {
	let mut g = Graph::new(n);
	for u in 0..n {
		for v in (u + 1)..n {
			g.add_edge(u, v).expect("valid complete graph edge");
		}
	}
	g
}

pub fn path_graph(n: usize) -> Graph {
	let mut g = Graph::new(n);
	for u in 0..n.saturating_sub(1) {
		g.add_edge(u, u + 1).expect("valid path graph edge");
	}
	g
}

pub fn star_graph(n: usize) -> Graph {
	let mut g = Graph::new(n);
	for v in 1..n {
		g.add_edge(0, v).expect("valid star graph edge");
	}
	g
}

pub fn path_list(n: usize) -> AdjacencyList {
	let mut lists = AdjacencyList::new(n);
	for u in 0..n.saturating_sub(1) {
		lists.add_edge(u, u + 1).expect("valid path edge");
	}
	lists
}

pub fn star_list(n: usize) -> AdjacencyList {
	let mut lists = AdjacencyList::new(n);
	for v in 1..n {
		lists.add_edge(0, v).expect("valid star edge");
	}
	lists
}

pub fn path_matrix(n: usize) -> AdjacencyMatrix {
	let mut matrix = AdjacencyMatrix::new(n);
	for u in 0..n.saturating_sub(1) {
		matrix.add_edge(u, u + 1).expect("valid path edge");
	}
	matrix
}

use std::io::{self, Write};
use std::mem::size_of;
use std::time::Instant;

use crate::error::Representation;
use crate::graph::Graph;
use crate::presets;
use crate::validation;

fn read_line(prompt: &str) -> Option<String> {
	print!("{}", prompt);
	io::stdout().flush().ok()?;
	let mut input = String::new();
	let bytes = io::stdin().read_line(&mut input).ok()?;
	if bytes == 0 {
		return None;
	}
	Some(input.trim().to_string())
}

pub fn parse_isize(token: &str) -> Result<isize, std::num::ParseIntError> {
	let normalized = token.replace(['\u{2212}', '–', '—'], "-");
	normalized.parse::<isize>()
}

pub fn parse_usize(token: &str) -> Result<usize, String> {
	let val = parse_isize(token).map_err(|_| format!("'{}' is not a valid integer", token))?;
	if val < 0 {
		Err(format!("'{}' cannot be negative", token))
	} else {
		Ok(val as usize)
	}
}

pub fn parse_edge_pairs(input: &str) -> Result<Vec<(isize, isize)>, String> {
	let mut tokens = Vec::new();
	for part in input.split([',', ';']) {
		for item in part.split_whitespace() {
			let normalized = item.replace(['\u{2212}', '–', '—'], "-");
			if let Some(pos) = normalized
				.char_indices()
				.skip(1)
				.find(|&(_, ch)| ch == '-')
				.map(|(idx, _)| idx)
			{
				let left = &normalized[..pos];
				let right = &normalized[pos + 1..];
				if !left.is_empty() && !right.is_empty() {
					tokens.push(left.to_string());
					tokens.push(right.to_string());
					continue;
				}
			}
			tokens.push(normalized);
		}
	}

	if tokens.is_empty() {
		return Err("no vertices entered".to_string());
	}
	if tokens.len() % 2 != 0 {
		return Err("expected pairs of vertices (e.g. '0 1' or '0-1, 0-2')".to_string());
	}

	let mut pairs = Vec::with_capacity(tokens.len() / 2);
	for chunk in tokens.chunks(2) {
		let u = parse_isize(&chunk[0]).map_err(|_| format!("invalid vertex '{}'", chunk[0]))?;
		let v = parse_isize(&chunk[1]).map_err(|_| format!("invalid vertex '{}'", chunk[1]))?;
		pairs.push((u, v));
	}
	Ok(pairs)
}

fn select_representation() -> Option<Representation> {
	let input = read_line("Representation [l - lists (default), m - matrix]: ")?;
	match input.to_ascii_lowercase().as_str() {
		"m" | "matrix" => Some(Representation::Matrix),
		_ => Some(Representation::Lists),
	}
}

fn check_graph_invariants(graph: &Graph) {
	match graph.validate_invariants() {
		Ok(()) => println!("Invariants G1-G4: OK"),
		Err(err) => println!("Invariant check failed: {}", err),
	}
}

fn run_stress_benchmarks() {
	let n_list = 100_000usize;
	let t0 = Instant::now();
	let path = presets::path_list(n_list);
	let build_path_ms = t0.elapsed().as_secs_f64() * 1000.0;
	let t1 = Instant::now();
	let dfs_path = path.dfs(0).expect("valid dfs on path");
	let dfs_path_ms = t1.elapsed().as_secs_f64() * 1000.0;
	let t2 = Instant::now();
	let bfs_path = path.bfs(0).expect("valid bfs on path");
	let bfs_path_ms = t2.elapsed().as_secs_f64() * 1000.0;
	println!(
		"[6.5 Path n={}] build={:.2} ms, DFS={:.2} ms (visited {}), BFS={:.2} ms (dist[{}]={:?})",
		n_list,
		build_path_ms,
		dfs_path_ms,
		dfs_path.entry_order.len(),
		bfs_path_ms,
		n_list - 1,
		bfs_path.distances[n_list - 1]
	);

	let t3 = Instant::now();
	let star = presets::star_list(n_list);
	let build_star_ms = t3.elapsed().as_secs_f64() * 1000.0;
	let t4 = Instant::now();
	let bfs_star = star.bfs(0).expect("valid bfs on star");
	let bfs_star_ms = t4.elapsed().as_secs_f64() * 1000.0;
	let t5 = Instant::now();
	let dfs_star = star.dfs(0).expect("valid dfs on star");
	let dfs_star_ms = t5.elapsed().as_secs_f64() * 1000.0;
	let all_dist_one = bfs_star.distances[1..].iter().all(|&d| d == Some(1));
	println!(
		"[6.6 Star n={}] build={:.2} ms, BFS={:.2} ms (all leaves dist 1: {}), DFS={:.2} ms (visited {})",
		n_list,
		build_star_ms,
		bfs_star_ms,
		all_dist_one,
		dfs_star_ms,
		dfs_star.entry_order.len()
	);

	let n_mat = 2_000usize;
	let t6 = Instant::now();
	let matrix = presets::path_matrix(n_mat);
	let build_mat_ms = t6.elapsed().as_secs_f64() * 1000.0;
	let t7 = Instant::now();
	let bfs_mat = matrix.bfs(0).expect("valid bfs on matrix");
	let bfs_mat_ms = t7.elapsed().as_secs_f64() * 1000.0;
	let t8 = Instant::now();
	let dfs_mat = matrix.dfs(0).expect("valid dfs on matrix");
	let dfs_mat_ms = t8.elapsed().as_secs_f64() * 1000.0;
	let approx_bytes =
		n_mat * n_mat * size_of::<u8>() + n_mat * size_of::<Vec<u8>>() + size_of::<usize>();
	println!(
		"[6.7 Matrix n={}] memory~{:.2} MiB ({} bytes), build={:.2} ms, BFS={:.2} ms (dist[{}]={:?}), DFS={:.2} ms (visited {})",
		n_mat,
		approx_bytes as f64 / (1024.0 * 1024.0),
		approx_bytes,
		build_mat_ms,
		bfs_mat_ms,
		n_mat - 1,
		bfs_mat.distances[n_mat - 1],
		dfs_mat_ms,
		dfs_mat.entry_order.len()
	);
}

pub fn run() {
	let mut graph = Graph::empty();

	loop {
		println!(
			"\n=== Undirected Graph Menu (n = {}, m = {}) ===",
			graph.vertex_count(),
			graph.edge_count()
		);
		println!("1  - create / resize graph");
		println!("2  - add vertex");
		println!("3  - remove vertex");
		println!("4  - add edge(s)");
		println!("5  - remove edge");
		println!("6  - load preset test graph (A, B, C, D, E, K_n, P_n, S_n)");
		println!("7  - BFS (breadth-first search)");
		println!("8  - DFS (depth-first search)");
		println!("9  - traverse all connected components");
		println!("10 - build spanning tree / forest");
		println!("11 - compare matrix vs adjacency lists");
		println!("12 - validate invariants G1-G4 & degrees");
		println!("13 - run stress benchmarks (6.5, 6.6, 6.7)");
		println!("p  - print graph (lists & matrix)");
		println!("c  - clear graph");
		println!("e  - exit");

		let Some(choice) = read_line("Choice: ") else {
			break;
		};

		match choice.as_str() {
			"1" => {
				let Some(mode) = read_line("Mode [n - new empty graph, r - resize existing]: ")
				else {
					break;
				};
				let Some(raw_n) = read_line("Enter vertex count n: ") else {
					break;
				};
				match parse_usize(&raw_n) {
					Ok(n) => {
						if mode.eq_ignore_ascii_case("r") {
							graph.resize(n);
							println!("Resized graph to {} vertices.", n);
						} else {
							graph = Graph::new(n);
							println!("Created new graph with {} vertices.", n);
						}
						check_graph_invariants(&graph);
					}
					Err(msg) => println!("Error: {}", msg),
				}
			}
			"2" => {
				let idx = graph.add_vertex();
				println!(
					"Added vertex {}. Total vertices: {}.",
					idx,
					graph.vertex_count()
				);
				check_graph_invariants(&graph);
			}
			"3" => {
				let Some(raw_v) = read_line("Enter vertex index to remove: ") else {
					break;
				};
				match parse_isize(&raw_v) {
					Ok(v) => match graph.remove_vertex(v) {
						Ok(()) => {
							println!("Removed vertex {}.", v);
							check_graph_invariants(&graph);
						}
						Err(err) => println!("Rejected: {}", err),
					},
					Err(_) => println!("Error: invalid integer."),
				}
			}
			"4" => {
				let Some(raw_edges) = read_line("Enter edge(s) (e.g. '0 1' or '0-1, 0-2, 1-3'): ")
				else {
					break;
				};
				match parse_edge_pairs(&raw_edges) {
					Ok(pairs) => {
						let mut added = 0usize;
						for (u, v) in pairs {
							match graph.add_edge(u, v) {
								Ok(()) => added += 1,
								Err(err) => println!("Rejected ({}, {}): {}", u, v, err),
							}
						}
						println!("Added {} edge(s). Total m = {}.", added, graph.edge_count());
						check_graph_invariants(&graph);
					}
					Err(msg) => println!("Error: {}", msg),
				}
			}
			"5" => {
				let Some(raw_edge) = read_line("Enter edge to remove (e.g. '0 1' or '0-1'): ")
				else {
					break;
				};
				match parse_edge_pairs(&raw_edge) {
					Ok(pairs) => {
						for (u, v) in pairs {
							match graph.remove_edge(u, v) {
								Ok(()) => println!("Removed edge ({}, {}).", u, v),
								Err(err) => println!("Rejected ({}, {}): {}", u, v, err),
							}
						}
						check_graph_invariants(&graph);
					}
					Err(msg) => println!("Error: {}", msg),
				}
			}
			"6" => {
				let Some(preset) = read_line("Preset [A, B, C, D, E, K, P, S]: ") else {
					break;
				};
				match preset.to_ascii_uppercase().as_str() {
					"A" => {
						graph = presets::graph_a();
						println!("Loaded preset Graph A (n = 7, m = 8).");
						check_graph_invariants(&graph);
					}
					"B" => {
						graph = presets::graph_b();
						println!("Loaded preset Graph B (n = 8, m = 5).");
						check_graph_invariants(&graph);
					}
					"C" => {
						graph = presets::graph_c();
						println!("Loaded preset Graph C (K4, n = 4, m = 6).");
						check_graph_invariants(&graph);
					}
					"D" => {
						graph = presets::graph_d();
						println!("Loaded preset Graph D (path, n = 5, m = 4).");
						check_graph_invariants(&graph);
					}
					"E" => {
						graph = presets::graph_e();
						println!("Loaded preset Graph E (cycle, n = 5, m = 5).");
						check_graph_invariants(&graph);
					}
					"K" => {
						let Some(raw_n) = read_line("Enter n for complete graph K_n: ") else {
							break;
						};
						match parse_usize(&raw_n) {
							Ok(n) => {
								graph = presets::complete_graph(n);
								println!(
									"Loaded complete graph K_{} (n = {}, m = {}).",
									n,
									graph.vertex_count(),
									graph.edge_count()
								);
								check_graph_invariants(&graph);
							}
							Err(msg) => println!("Error: {}", msg),
						}
					}
					"P" => {
						let Some(raw_n) = read_line("Enter n for path graph P_n: ") else {
							break;
						};
						match parse_usize(&raw_n) {
							Ok(n) => {
								graph = presets::path_graph(n);
								println!(
									"Loaded path graph P_{} (n = {}, m = {}).",
									n,
									graph.vertex_count(),
									graph.edge_count()
								);
								check_graph_invariants(&graph);
							}
							Err(msg) => println!("Error: {}", msg),
						}
					}
					"S" => {
						let Some(raw_n) = read_line("Enter n for star graph S_n: ") else {
							break;
						};
						match parse_usize(&raw_n) {
							Ok(n) => {
								graph = presets::star_graph(n);
								println!(
									"Loaded star graph S_{} (n = {}, m = {}).",
									n,
									graph.vertex_count(),
									graph.edge_count()
								);
								check_graph_invariants(&graph);
							}
							Err(msg) => println!("Error: {}", msg),
						}
					}
					_ => println!("Unknown preset."),
				}
			}
			"7" => {
				let Some(repr) = select_representation() else {
					break;
				};
				let Some(raw_start) = read_line("Start vertex: ") else {
					break;
				};
				match parse_isize(&raw_start) {
					Ok(start) => {
						let res =
							validation::validate_algorithm_t3(&graph, |g| g.bfs_on(start, repr));
						match res {
							Ok(Ok(bfs_res)) => {
								println!("[{}]", repr);
								println!("{}", bfs_res);
								println!("Invariant T3: OK");
							}
							Ok(Err(err)) => println!("Rejected: {}", err),
							Err(inv_err) => println!("Invariant violation: {}", inv_err),
						}
					}
					Err(_) => println!("Error: invalid integer."),
				}
			}
			"8" => {
				let Some(repr) = select_representation() else {
					break;
				};
				let Some(raw_start) = read_line("Start vertex: ") else {
					break;
				};
				match parse_isize(&raw_start) {
					Ok(start) => {
						let res =
							validation::validate_algorithm_t3(&graph, |g| g.dfs_on(start, repr));
						match res {
							Ok(Ok(dfs_res)) => {
								println!("[{}]", repr);
								println!("{}", dfs_res);
								println!("Invariant T3: OK");
							}
							Ok(Err(err)) => println!("Rejected: {}", err),
							Err(inv_err) => println!("Invariant violation: {}", inv_err),
						}
					}
					Err(_) => println!("Error: invalid integer."),
				}
			}
			"9" => {
				let Some(repr) = select_representation() else {
					break;
				};
				let Some(method) = read_line("Traversal [d - DFS (default), b - BFS]: ") else {
					break;
				};
				if method.eq_ignore_ascii_case("b") {
					let res = graph.traverse_all_bfs_on(repr);
					println!("[BFS All Components on {}]", repr);
					print!("{}", res);
				} else {
					let res = graph.traverse_all_dfs_on(repr);
					println!("[DFS All Components on {}]", repr);
					print!("{}", res);
				}
			}
			"10" => {
				let Some(repr) = select_representation() else {
					break;
				};
				let Some(method) = read_line("Method [b - BFS, d - DFS, a - both (default)]: ")
				else {
					break;
				};
				let Some(raw_start) =
					read_line("Start vertex (press Enter for default 0 / forest): ")
				else {
					break;
				};

				let run_bfs = !method.eq_ignore_ascii_case("d");
				let run_dfs = !method.eq_ignore_ascii_case("b");

				if raw_start.is_empty() {
					if run_bfs {
						match validation::validate_algorithm_t3(&graph, |g| {
							g.spanning_forest_bfs_on(repr)
						}) {
							Ok(st) => {
								println!("[BFS Spanning Forest on {}] {}", repr, st);
								match graph.validate_spanning_tree(&st) {
									Ok(()) => println!("Invariants T1-T3: OK"),
									Err(err) => println!("Spanning check failed: {}", err),
								}
							}
							Err(err) => println!("T3 failed: {}", err),
						}
					}
					if run_dfs {
						match validation::validate_algorithm_t3(&graph, |g| {
							g.spanning_forest_dfs_on(repr)
						}) {
							Ok(st) => {
								println!("[DFS Spanning Forest on {}] {}", repr, st);
								match graph.validate_spanning_tree(&st) {
									Ok(()) => println!("Invariants T1-T3: OK"),
									Err(err) => println!("Spanning check failed: {}", err),
								}
							}
							Err(err) => println!("T3 failed: {}", err),
						}
					}
				} else {
					match parse_isize(&raw_start) {
						Ok(start) => {
							if run_bfs {
								match validation::validate_algorithm_t3(&graph, |g| {
									g.spanning_tree_bfs_on(start, repr)
								}) {
									Ok(Ok(st)) => {
										println!("[BFS Spanning Tree on {}] {}", repr, st);
										match graph.validate_spanning_tree(&st) {
											Ok(()) => println!("Invariants T1-T3: OK"),
											Err(err) => println!("Spanning check failed: {}", err),
										}
									}
									Ok(Err(err)) => println!("Rejected: {}", err),
									Err(err) => println!("T3 failed: {}", err),
								}
							}
							if run_dfs {
								match validation::validate_algorithm_t3(&graph, |g| {
									g.spanning_tree_dfs_on(start, repr)
								}) {
									Ok(Ok(st)) => {
										println!("[DFS Spanning Tree on {}] {}", repr, st);
										match graph.validate_spanning_tree(&st) {
											Ok(()) => println!("Invariants T1-T3: OK"),
											Err(err) => println!("Spanning check failed: {}", err),
										}
									}
									Ok(Err(err)) => println!("Rejected: {}", err),
									Err(err) => println!("T3 failed: {}", err),
								}
							}
						}
						Err(_) => println!("Error: invalid integer."),
					}
				}
			}
			"11" => {
				let Some(raw_start) = read_line("Start vertex to compare: ") else {
					break;
				};
				match parse_isize(&raw_start) {
					Ok(start) => match graph.compare_representations(start) {
						Ok(cmp) => {
							println!("BFS matches:               {}", cmp.bfs_matches);
							println!("DFS matches:               {}", cmp.dfs_matches);
							println!("BFS spanning tree matches: {}", cmp.bfs_spanning_matches);
							println!("DFS spanning tree matches: {}", cmp.dfs_spanning_matches);
						}
						Err(err) => println!("Rejected: {}", err),
					},
					Err(_) => println!("Error: invalid integer."),
				}
			}
			"12" => {
				let degrees = graph.degrees();
				let sum: usize = degrees.iter().sum();
				println!("Degrees: {:?}", degrees);
				println!(
					"Degree sum: {}, Matrix ones: {}, 2m: {}",
					sum,
					graph.matrix().ones_count(),
					2 * graph.edge_count()
				);
				check_graph_invariants(&graph);
			}
			"13" => {
				run_stress_benchmarks();
			}
			"p" | "P" => {
				print!("{}", graph);
			}
			"c" | "C" => {
				let Some(mode) =
					read_line("Clear [a - all vertices & edges (default), e - edges only]: ")
				else {
					break;
				};
				if mode.eq_ignore_ascii_case("e") {
					graph.clear_edges();
					println!(
						"Cleared all edges (kept {} vertices).",
						graph.vertex_count()
					);
				} else {
					graph.clear();
					println!("Graph cleared.");
				}
				check_graph_invariants(&graph);
			}
			"e" | "E" => {
				println!("Exiting.");
				break;
			}
			_ => println!("Invalid option."),
		}
	}
}

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edge {
	pub u: usize,
	pub v: usize,
}

impl Edge {
	pub fn new(a: usize, b: usize) -> Self {
		if a <= b {
			Self { u: a, v: b }
		} else {
			Self { u: b, v: a }
		}
	}
}

impl fmt::Display for Edge {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}-{}", self.u, self.v)
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Representation {
	Matrix,
	Lists,
}

impl fmt::Display for Representation {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Matrix => write!(f, "Adjacency Matrix"),
			Self::Lists => write!(f, "Adjacency Lists"),
		}
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
	InvalidVertex(isize),
	SelfLoop(usize),
	DuplicateEdge(usize, usize),
	EdgeNotFound(usize, usize),
	InvariantViolation(String),
}

impl fmt::Display for GraphError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::InvalidVertex(v) => write!(f, "invalid vertex index: {}", v),
			Self::SelfLoop(v) => write!(f, "self-loops are not allowed: ({}, {})", v, v),
			Self::DuplicateEdge(u, v) => write!(f, "duplicate edge is not allowed: ({}, {})", u, v),
			Self::EdgeNotFound(u, v) => write!(f, "edge not found: ({}, {})", u, v),
			Self::InvariantViolation(msg) => write!(f, "invariant violation: {}", msg),
		}
	}
}

impl std::error::Error for GraphError {}

pub trait VertexIndex: Copy {
	fn resolve(self, vertex_count: usize) -> Result<usize, GraphError>;
}

impl VertexIndex for usize {
	fn resolve(self, vertex_count: usize) -> Result<usize, GraphError> {
		if self >= vertex_count {
			let raw = isize::try_from(self).unwrap_or(isize::MAX);
			Err(GraphError::InvalidVertex(raw))
		} else {
			Ok(self)
		}
	}
}

impl VertexIndex for isize {
	fn resolve(self, vertex_count: usize) -> Result<usize, GraphError> {
		if self < 0 || (self as usize) >= vertex_count {
			Err(GraphError::InvalidVertex(self))
		} else {
			Ok(self as usize)
		}
	}
}

impl VertexIndex for i32 {
	fn resolve(self, vertex_count: usize) -> Result<usize, GraphError> {
		(self as isize).resolve(vertex_count)
	}
}

impl VertexIndex for i64 {
	fn resolve(self, vertex_count: usize) -> Result<usize, GraphError> {
		match isize::try_from(self) {
			Ok(val) => val.resolve(vertex_count),
			Err(_) => {
				let bound = if self < 0 { isize::MIN } else { isize::MAX };
				Err(GraphError::InvalidVertex(bound))
			}
		}
	}
}

impl VertexIndex for u32 {
	fn resolve(self, vertex_count: usize) -> Result<usize, GraphError> {
		(self as usize).resolve(vertex_count)
	}
}

impl VertexIndex for u64 {
	fn resolve(self, vertex_count: usize) -> Result<usize, GraphError> {
		match usize::try_from(self) {
			Ok(val) => val.resolve(vertex_count),
			Err(_) => Err(GraphError::InvalidVertex(isize::MAX)),
		}
	}
}

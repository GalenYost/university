use std::fmt;
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub fn dist_sq(&self, other: &Point2D) -> f64 {
        (self.x - other.x).powi(2) + (self.y - other.y).powi(2)
    }
}

pub struct KdNode {
    pub point: Point2D,
    pub left: Option<Box<KdNode>>,
    pub right: Option<Box<KdNode>>,
}

impl KdNode {
    pub fn new(point: Point2D) -> Self {
        Self {
            point,
            left: None,
            right: None,
        }
    }

    pub fn insert(
        node: Option<Box<KdNode>>,
        point: Point2D,
        depth: usize,
    ) -> (Option<Box<KdNode>>, bool) {
        let mut n = match node {
            Some(n) => n,
            None => return (Some(Box::new(KdNode::new(point))), true),
        };

        if n.point == point {
            return (Some(n), false);
        }

        let axis = depth % 2;
        let is_less = if axis == 0 {
            point.x < n.point.x
        } else {
            point.y < n.point.y
        };

        let inserted;
        if is_less {
            let (new_left, res) = Self::insert(n.left.take(), point, depth + 1);
            n.left = new_left;
            inserted = res;
        } else {
            let (new_right, res) = Self::insert(n.right.take(), point, depth + 1);
            n.right = new_right;
            inserted = res;
        }

        (Some(n), inserted)
    }

    pub fn delete(
        node: Option<Box<KdNode>>,
        point: Point2D,
        depth: usize,
    ) -> (Option<Box<KdNode>>, bool) {
        let mut n = match node {
            Some(n) => n,
            None => return (None, false),
        };

        let axis = depth % 2;

        if n.point == point {
            if n.right.is_some() {
                let min_point = Self::find_min(n.right.as_ref(), axis, depth + 1);
                n.point = min_point;
                let (new_right, _) = Self::delete(n.right.take(), min_point, depth + 1);
                n.right = new_right;
            } else if n.left.is_some() {
                let min_point = Self::find_min(n.left.as_ref(), axis, depth + 1);
                n.point = min_point;
                let (new_right, _) = Self::delete(n.left.take(), min_point, depth + 1);
                n.right = new_right;
                n.left = None;
            } else {
                return (None, true);
            }
            return (Some(n), true);
        }

        let is_less = if axis == 0 {
            point.x < n.point.x
        } else {
            point.y < n.point.y
        };

        let deleted;
        if is_less {
            let (new_left, res) = Self::delete(n.left.take(), point, depth + 1);
            n.left = new_left;
            deleted = res;
        } else {
            let (new_right, res) = Self::delete(n.right.take(), point, depth + 1);
            n.right = new_right;
            deleted = res;
        }

        (Some(n), deleted)
    }

    fn find_min(node: Option<&Box<KdNode>>, target_axis: usize, depth: usize) -> Point2D {
        let n = node.unwrap();
        let current_axis = depth % 2;

        if current_axis == target_axis {
            if n.left.is_none() {
                return n.point;
            }
            return Self::find_min(n.left.as_ref(), target_axis, depth + 1);
        }

        let mut min_p = n.point;
        if let Some(left) = n.left.as_ref() {
            let p = Self::find_min(Some(left), target_axis, depth + 1);
            if (target_axis == 0 && p.x < min_p.x) || (target_axis == 1 && p.y < min_p.y) {
                min_p = p;
            }
        }
        if let Some(right) = n.right.as_ref() {
            let p = Self::find_min(Some(right), target_axis, depth + 1);
            if (target_axis == 0 && p.x < min_p.x) || (target_axis == 1 && p.y < min_p.y) {
                min_p = p;
            }
        }

        min_p
    }

    pub fn nearest(
        node: Option<&Box<KdNode>>,
        target: Point2D,
        depth: usize,
        best: &mut Option<(Point2D, f64)>,
    ) {
        let n = match node {
            Some(n) => n,
            None => return,
        };

        let d_sq = n.point.dist_sq(&target);
        match best {
            Some((_, best_d_sq)) if d_sq < *best_d_sq => *best = Some((n.point, d_sq)),
            None => *best = Some((n.point, d_sq)),
            _ => {}
        }

        let axis = depth % 2;
        let (target_val, node_val) = if axis == 0 {
            (target.x, n.point.x)
        } else {
            (target.y, n.point.y)
        };

        let (next_node, other_node) = if target_val < node_val {
            (&n.left, &n.right)
        } else {
            (&n.right, &n.left)
        };

        Self::nearest(next_node.as_ref(), target, depth + 1, best);

        let best_d_sq = best.unwrap().1;
        let axis_dist_sq = (target_val - node_val).powi(2);

        if axis_dist_sq < best_d_sq {
            Self::nearest(other_node.as_ref(), target, depth + 1, best);
        }
    }
}

impl fmt::Display for KdNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        format_rec(Some(self), 0, "Root", f)
    }
}

fn format_rec(
    node: Option<&KdNode>,
    depth: usize,
    prefix: &str,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    if let Some(n) = node {
        let axis = if depth % 2 == 0 { "X" } else { "Y" };
        writeln!(
            f,
            "{:indent$}[{}] Point ({}, {}) [Split axis: {}]",
            "",
            prefix,
            n.point.x,
            n.point.y,
            axis,
            indent = depth * 4
        )?;
        format_rec(n.left.as_deref(), depth + 1, "L", f)?;
        format_rec(n.right.as_deref(), depth + 1, "R", f)?;
    }
    Ok(())
}

fn read_point(prompt: &str) -> Option<Point2D> {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }

    let x: f64 = parts[0].parse().ok().filter(|v: &f64| v.is_finite())?;
    let y: f64 = parts[1].parse().ok().filter(|v: &f64| v.is_finite())?;

    Some(Point2D { x, y })
}

fn main() {
    let mut root: Option<Box<KdNode>> = None;

    loop {
        println!("\nOptions:");
        println!("1 - add point");
        println!("2 - delete point");
        println!("3 - find nearest neighbor");
        println!("p - print tree");
        println!("e - exit");
        print!("Select option: ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => {
                if let Some(p) = read_point("Enter X Y coordinates space-separated: ") {
                    let (new_root, added) = KdNode::insert(root, p, 0);
                    root = new_root;
                    if added {
                        println!("Success: Point ({}, {}) added.", p.x, p.y);
                    } else {
                        println!("Rejected: Point ({}, {}) already exists.", p.x, p.y);
                    }
                } else {
                    println!("Error: Exactly 2 valid numbers required.");
                }
            }
            "2" => {
                if let Some(p) = read_point("Enter X Y coordinates to delete: ") {
                    let (new_root, deleted) = KdNode::delete(root, p, 0);
                    root = new_root;
                    if deleted {
                        println!("Success: Point ({}, {}) deleted.", p.x, p.y);
                    } else {
                        println!("Rejected: Point ({}, {}) not found.", p.x, p.y);
                    }
                } else {
                    println!("Error: Exactly 2 valid numbers required.");
                }
            }
            "3" => {
                if let Some(p) = read_point("Enter target X Y coordinates: ") {
                    let mut best = None;
                    KdNode::nearest(root.as_ref(), p, 0, &mut best);

                    if let Some((nearest, dist_sq)) = best {
                        println!(
                            "Nearest point: ({}, {}), Distance: {:.2} (d^2: {:.2})",
                            nearest.x,
                            nearest.y,
                            dist_sq.sqrt(),
                            dist_sq
                        );
                    } else {
                        println!("Tree is empty.");
                    }
                } else {
                    println!("Error: Exactly 2 valid numbers required.");
                }
            }
            "p" => {
                if let Some(ref node) = root {
                    print!("{}", node);
                } else {
                    println!("Tree is empty.");
                }
            }
            "e" => break,
            _ => println!("Invalid option selected!"),
        }
    }
}

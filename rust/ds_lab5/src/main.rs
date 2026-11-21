use std::collections::HashSet;
use std::fmt;
use std::io::{self, Write};

pub struct Node {
    pub key: i32,
    pub degree: usize,
    pub parent: *mut Node,
    pub child: *mut Node,
    pub sibling: *mut Node,
}

impl Node {
    pub fn new(key: i32) -> *mut Self {
        Box::into_raw(Box::new(Node {
            key,
            degree: 0,
            parent: std::ptr::null_mut(),
            child: std::ptr::null_mut(),
            sibling: std::ptr::null_mut(),
        }))
    }
}

fn binomial_coeff(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    let mut res = 1;
    for i in 0..k {
        res = res * (n - i) / (i + 1);
    }
    res
}

pub struct BinomialHeap {
    head: *mut Node,
}

impl Default for BinomialHeap {
    fn default() -> Self {
        Self::new()
    }
}

impl BinomialHeap {
    pub fn new() -> Self {
        Self {
            head: std::ptr::null_mut(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_null()
    }

    unsafe fn link(y: *mut Node, z: *mut Node) {
        unsafe {
            (*y).parent = z;
            (*y).sibling = (*z).child;
            (*z).child = y;
            (*z).degree += 1;
        }
    }

    unsafe fn merge_root_lists(mut h1: *mut Node, mut h2: *mut Node) -> *mut Node {
        unsafe {
            if h1.is_null() {
                return h2;
            }
            if h2.is_null() {
                return h1;
            }

            let head: *mut Node;
            let mut tail: *mut Node;

            if (*h1).degree <= (*h2).degree {
                head = h1;
                h1 = (*h1).sibling;
            } else {
                head = h2;
                h2 = (*h2).sibling;
            }
            tail = head;

            while !h1.is_null() && !h2.is_null() {
                if (*h1).degree <= (*h2).degree {
                    (*tail).sibling = h1;
                    tail = h1;
                    h1 = (*h1).sibling;
                } else {
                    (*tail).sibling = h2;
                    tail = h2;
                    h2 = (*h2).sibling;
                }
            }

            if !h1.is_null() {
                (*tail).sibling = h1;
            } else {
                (*tail).sibling = h2;
            }

            head
        }
    }

    pub fn union(&mut self, other: &mut BinomialHeap) {
        unsafe {
            let mut head = Self::merge_root_lists(self.head, other.head);
            self.head = std::ptr::null_mut();
            other.head = std::ptr::null_mut();

            if head.is_null() {
                return;
            }

            let mut prev: *mut Node = std::ptr::null_mut();
            let mut curr: *mut Node = head;
            let mut next: *mut Node = (*curr).sibling;

            while !next.is_null() {
                if (*curr).degree != (*next).degree
                    || (!(*next).sibling.is_null() && (*(*next).sibling).degree == (*curr).degree)
                {
                    prev = curr;
                    curr = next;
                } else if (*curr).key <= (*next).key {
                    (*curr).sibling = (*next).sibling;
                    Self::link(next, curr);
                } else {
                    if prev.is_null() {
                        head = next;
                    } else {
                        (*prev).sibling = next;
                    }
                    Self::link(curr, next);
                    curr = next;
                }
                next = (*curr).sibling;
            }

            self.head = head;
        }
    }

    pub fn insert(&mut self, key: i32) -> bool {
        if !self.search(key).is_null() {
            return false;
        }
        let node = Node::new(key);
        let mut single = BinomialHeap { head: node };
        self.union(&mut single);
        true
    }

    pub fn peek_min(&self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }
        unsafe {
            let mut min_val = (*self.head).key;
            let mut curr = (*self.head).sibling;
            while !curr.is_null() {
                if (*curr).key < min_val {
                    min_val = (*curr).key;
                }
                curr = (*curr).sibling;
            }
            Some(min_val)
        }
    }

    pub fn extract_min(&mut self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }

        unsafe {
            let mut min_node = self.head;
            let mut prev_min: *mut Node = std::ptr::null_mut();

            let mut prev = self.head;
            let mut curr = (*self.head).sibling;

            while !curr.is_null() {
                if (*curr).key < (*min_node).key {
                    min_node = curr;
                    prev_min = prev;
                }
                prev = curr;
                curr = (*curr).sibling;
            }

            if prev_min.is_null() {
                self.head = (*min_node).sibling;
            } else {
                (*prev_min).sibling = (*min_node).sibling;
            }

            let mut child = (*min_node).child;
            let mut rev_children: *mut Node = std::ptr::null_mut();

            while !child.is_null() {
                let next_child = (*child).sibling;
                (*child).parent = std::ptr::null_mut();
                (*child).sibling = rev_children;
                rev_children = child;
                child = next_child;
            }

            let min_val = (*min_node).key;
            drop(Box::from_raw(min_node));

            let mut children_heap = BinomialHeap { head: rev_children };
            self.union(&mut children_heap);

            Some(min_val)
        }
    }

    pub fn delete(&mut self, key: i32) -> bool {
        let target = self.search(key);
        if target.is_null() {
            return false;
        }

        unsafe {
            let mut node = target;
            let mut parent = (*node).parent;
            while !parent.is_null() {
                std::mem::swap(&mut (*node).key, &mut (*parent).key);
                node = parent;
                parent = (*node).parent;
            }

            let mut prev: *mut Node = std::ptr::null_mut();
            let mut curr = self.head;
            while !curr.is_null() && curr != node {
                prev = curr;
                curr = (*curr).sibling;
            }

            if curr.is_null() {
                return false;
            }

            if prev.is_null() {
                self.head = (*node).sibling;
            } else {
                (*prev).sibling = (*node).sibling;
            }

            let mut child = (*node).child;
            let mut rev_children: *mut Node = std::ptr::null_mut();
            while !child.is_null() {
                let next_child = (*child).sibling;
                (*child).parent = std::ptr::null_mut();
                (*child).sibling = rev_children;
                rev_children = child;
                child = next_child;
            }

            drop(Box::from_raw(node));

            let mut children_heap = BinomialHeap { head: rev_children };
            self.union(&mut children_heap);

            true
        }
    }

    pub fn search(&self, key: i32) -> *mut Node {
        unsafe fn search_forest(curr: *mut Node, key: i32) -> *mut Node {
            unsafe {
                let mut n = curr;
                while !n.is_null() {
                    if (*n).key == key {
                        return n;
                    }
                    if key > (*n).key {
                        let found = search_forest((*n).child, key);
                        if !found.is_null() {
                            return found;
                        }
                    }
                    n = (*n).sibling;
                }
                std::ptr::null_mut()
            }
        }

        unsafe { search_forest(self.head, key) }
    }

    pub fn total_nodes(&self) -> usize {
        let mut total = 0;
        let mut curr = self.head;
        unsafe {
            while !curr.is_null() {
                total += 1 << (*curr).degree;
                curr = (*curr).sibling;
            }
        }
        total
    }

    pub fn tree_count_info(&self) -> TreeCountInfo {
        let mut tree_count = 0;
        let mut degrees = Vec::new();
        let mut curr = self.head;

        unsafe {
            while !curr.is_null() {
                tree_count += 1;
                degrees.push((*curr).degree);
                curr = (*curr).sibling;
            }
        }

        let total_nodes = self.total_nodes();

        TreeCountInfo {
            tree_count_dec: tree_count,
            tree_count_bin: format!("{:b}", tree_count),
            total_nodes_dec: total_nodes,
            total_nodes_bin: format!("{:b}", total_nodes),
            degrees,
        }
    }

    pub fn validate_invariants(&self) -> Result<(), String> {
        let n = self.total_nodes();
        let mut visited = HashSet::new();

        let mut root_count = 0;
        let mut root_degrees = Vec::new();
        let mut prev_degree: Option<usize> = None;
        let mut total_counted_nodes = 0;

        let mut curr = self.head;
        while !curr.is_null() {
            root_count += 1;
            let deg = unsafe { (*curr).degree };

            if let Some(prev) = prev_degree {
                if deg <= prev {
                    return Err(format!(
                        "I2 violation: root degrees not strictly increasing: {} <= {}",
                        deg, prev
                    ));
                }
            }
            prev_degree = Some(deg);
            root_degrees.push(deg);

            if !unsafe { (*curr).parent.is_null() } {
                return Err("I6 violation: root node has non-null parent pointer".to_string());
            }

            let mut depth_counts = vec![0; deg + 1];
            let tree_nodes = self.validate_node_recursive(curr, 0, &mut depth_counts, &mut visited)?;

            let expected_tree_nodes = 1 << deg;
            if tree_nodes != expected_tree_nodes {
                return Err(format!(
                    "I3 violation: tree B_{} has {} nodes, expected 2^{} = {}",
                    deg, tree_nodes, deg, expected_tree_nodes
                ));
            }

            for (depth, &count) in depth_counts.iter().enumerate() {
                let expected_c = binomial_coeff(deg, depth);
                if count != expected_c {
                    return Err(format!(
                        "I3 violation: tree B_{} at depth {} has {} nodes, expected C({}, {}) = {}",
                        deg, depth, count, deg, depth, expected_c
                    ));
                }
            }

            total_counted_nodes += tree_nodes;
            curr = unsafe { (*curr).sibling };
        }

        if total_counted_nodes != n {
            return Err(format!(
                "I1 violation: independent node count {} != total_nodes() {}",
                total_counted_nodes, n
            ));
        }

        let expected_tree_count = (n as u64).count_ones() as usize;
        if root_count != expected_tree_count {
            return Err(format!(
                "I2 violation: tree count {} != ones in binary representation of n ({} has {} ones)",
                root_count, n, expected_tree_count
            ));
        }

        for &deg in &root_degrees {
            if (n & (1 << deg)) == 0 {
                return Err(format!(
                    "I2 violation: root degree {} does not correspond to a set bit in n={}",
                    deg, n
                ));
            }
        }

        Ok(())
    }

    fn validate_node_recursive(
        &self,
        node: *mut Node,
        depth: usize,
        depth_counts: &mut [usize],
        visited: &mut HashSet<usize>,
    ) -> Result<usize, String> {
        let ptr_val = node as usize;
        if !visited.insert(ptr_val) {
            return Err("I6 violation: cycle detected in pointers".to_string());
        }

        if depth >= depth_counts.len() {
            return Err(format!("I3 violation: node depth {} exceeds tree degree", depth));
        }
        depth_counts[depth] += 1;

        let node_deg = unsafe { (*node).degree };
        let mut actual_children = 0;
        let mut child = unsafe { (*node).child };
        let mut sub_nodes = 1;

        let mut expected_child_deg = if node_deg > 0 { node_deg - 1 } else { 0 };

        while !child.is_null() {
            let child_deg = unsafe { (*child).degree };
            let child_parent = unsafe { (*child).parent };

            if child_parent != node {
                return Err("I6 violation: child.parent != parent".to_string());
            }

            if unsafe { (*node).key > (*child).key } {
                return Err(format!(
                    "I5 violation: parent key {} > child key {}",
                    unsafe { (*node).key },
                    unsafe { (*child).key }
                ));
            }

            if actual_children >= node_deg {
                return Err("I4 violation: actual children count exceeds degree".to_string());
            }

            if child_deg != expected_child_deg {
                return Err(format!(
                    "I4 violation: child index {} has degree {}, expected {}",
                    actual_children, child_deg, expected_child_deg
                ));
            }

            if expected_child_deg > 0 {
                expected_child_deg -= 1;
            }

            sub_nodes += self.validate_node_recursive(child, depth + 1, depth_counts, visited)?;
            actual_children += 1;
            child = unsafe { (*child).sibling };
        }

        if actual_children != node_deg {
            return Err(format!(
                "I4 violation: node degree field is {}, but actual children count is {}",
                node_deg, actual_children
            ));
        }

        Ok(sub_nodes)
    }

    pub fn clear(&mut self) {
        unsafe {
            Self::free_forest(self.head);
            self.head = std::ptr::null_mut();
        }
    }

    unsafe fn free_forest(mut curr: *mut Node) {
        unsafe {
            while !curr.is_null() {
                let next = (*curr).sibling;
                Self::free_forest((*curr).child);
                drop(Box::from_raw(curr));
                curr = next;
            }
        }
    }
}

impl Drop for BinomialHeap {
    fn drop(&mut self) {
        self.clear();
    }
}

#[derive(Debug, Clone)]
pub struct TreeCountInfo {
    pub tree_count_dec: usize,
    pub tree_count_bin: String,
    pub total_nodes_dec: usize,
    pub total_nodes_bin: String,
    pub degrees: Vec<usize>,
}

impl fmt::Display for TreeCountInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "================== Tree Count & Binary Info ==================")?;
        writeln!(f, "Count of binomial trees:")?;
        writeln!(f, "  - Decimal: {}", self.tree_count_dec)?;
        writeln!(f, "  - Binary : 0b{}", self.tree_count_bin)?;
        writeln!(f)?;
        writeln!(f, "Total number of nodes (N):")?;
        writeln!(f, "  - Decimal: {}", self.total_nodes_dec)?;
        writeln!(f, "  - Binary : 0b{}", self.total_nodes_bin)?;
        writeln!(f)?;
        writeln!(f, "Active binomial trees (B_k):")?;
        if self.degrees.is_empty() {
            writeln!(f, "  (heap is empty)")?;
        } else {
            for &deg in &self.degrees {
                let nodes_in_tree = 1 << deg;
                writeln!(
                    f,
                    "  - B_{:<2} : 2^{:<2} = {:<5} nodes (bit position 2^{})",
                    deg, deg, nodes_in_tree, deg
                )?;
            }
        }
        write!(f, "==============================================================")
    }
}

impl fmt::Display for BinomialHeap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.head.is_null() {
            return writeln!(f, "(Heap is empty)");
        }

        writeln!(f, "================== Binomial Forest ==================")?;
        let mut curr = self.head;
        let mut idx = 1;
        unsafe {
            while !curr.is_null() {
                let deg = (*curr).degree;
                let nodes = 1 << deg;
                writeln!(
                    f,
                    "\n--- [Tree #{}: B_{}] (degree = {}, nodes = {}) ---",
                    idx, deg, deg, nodes
                )?;
                Self::print_node(f, curr, "", true)?;
                curr = (*curr).sibling;
                idx += 1;
            }
        }
        writeln!(f, "=====================================================")
    }
}

impl BinomialHeap {
    unsafe fn print_node(
        f: &mut fmt::Formatter<'_>,
        node: *mut Node,
        prefix: &str,
        is_last: bool,
    ) -> fmt::Result {
        unsafe {
            let connector = if prefix.is_empty() {
                "   "
            } else if is_last {
                "└── "
            } else {
                "├── "
            };

            writeln!(
                f,
                "{}{}{} [B_{}]",
                prefix,
                connector,
                (*node).key,
                (*node).degree
            )?;

            let child_prefix = if prefix.is_empty() {
                "   ".to_string()
            } else if is_last {
                format!("{}    ", prefix)
            } else {
                format!("{}│   ", prefix)
            };

            let mut child = (*node).child;
            while !child.is_null() {
                let next_child = (*child).sibling;
                Self::print_node(f, child, &child_prefix, next_child.is_null())?;
                child = next_child;
            }

            Ok(())
        }
    }
}

fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn parse_key(s: &str) -> Result<i32, std::num::ParseIntError> {
    let normalized = s.replace(['\u{2212}', '–', '—'], "-");
    normalized.parse::<i32>()
}

fn main() {
    let mut heap = BinomialHeap::new();

    loop {
        println!("\nOptions:");
        println!("1 - add");
        println!("2 - delete");
        println!("3 - minimum node");
        println!("4 - get node count");
        println!("5 - decimal and binary info");
        println!("6 - search");
        println!("p - print");
        println!("c - clear");
        println!("e - exit");

        let choice = read_line("Choice: ");

        match choice.as_str() {
            "1" => {
                let input = read_line("Enter integer key(s) space-separated: ");
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.is_empty() {
                    println!("Error: No values entered.");
                } else {
                    let mut count = 0;
                    for p in parts {
                        if let Ok(key) = parse_key(p) {
                            if heap.insert(key) {
                                count += 1;
                            } else {
                                println!("Rejected: Key {} already exists (duplicates not allowed).", key);
                            }
                        } else {
                            println!("Warning: '{}' is not a valid i32 integer, skipped.", p);
                        }
                    }
                    println!("Successfully added {} node(s).", count);
                    if let Err(err) = heap.validate_invariants() {
                        println!("Invariant warning: {}", err);
                    }
                }
            }
            "2" => {
                let input = read_line("Enter key to delete: ");
                match parse_key(&input) {
                    Ok(key) => {
                        if heap.delete(key) {
                            println!("Successfully deleted node with key {}.", key);
                            if let Err(err) = heap.validate_invariants() {
                                println!("Invariant warning: {}", err);
                            }
                        } else {
                            println!("Node with key {} not found in heap.", key);
                        }
                    }
                    Err(_) => println!("Error: Please enter a valid i32 integer."),
                }
            }
            "3" => {
                match heap.extract_min() {
                    Some(min_key) => {
                        println!("Successfully extracted minimum node: {}.", min_key);
                        if let Err(err) = heap.validate_invariants() {
                            println!("Invariant warning: {}", err);
                        }
                    }
                    None => {
                        println!("Heap is empty.");
                    }
                }
            }
            "4" => {
                let count = heap.total_nodes();
                println!("Total node count: {}", count);
            }
            "5" => {
                let info = heap.tree_count_info();
                println!("{}", info);
            }
            "6" => {
                let input = read_line("Enter key to search: ");
                match parse_key(&input) {
                    Ok(key) => {
                        let node = heap.search(key);
                        if !node.is_null() {
                            unsafe {
                                println!(
                                    "Node found! Key: {}, Degree: {}, Has parent: {}, Has child: {}",
                                    (*node).key,
                                    (*node).degree,
                                    !(*node).parent.is_null(),
                                    !(*node).child.is_null()
                                );
                            }
                        } else {
                            println!("Node with key {} not found.", key);
                        }
                    }
                    Err(_) => println!("Error: Please enter a valid i32 integer."),
                }
            }
            "p" | "P" => {
                print!("{}", heap);
            }
            "c" | "C" => {
                heap.clear();
                println!("Heap cleared successfully.");
            }
            "e" | "E" => {
                println!("Exiting program.");
                break;
            }
            _ => {
                println!("Invalid option! Please try again.");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_heap() {
        let heap = BinomialHeap::new();
        assert!(heap.is_empty());
        assert_eq!(heap.total_nodes(), 0);
        assert!(heap.validate_invariants().is_ok());
        let info = heap.tree_count_info();
        assert_eq!(info.tree_count_dec, 0);
        assert_eq!(info.tree_count_bin, "0");
        assert_eq!(info.total_nodes_dec, 0);
        assert_eq!(info.total_nodes_bin, "0");
    }

    #[test]
    fn test_duplicate_rejection_2f() {
        let mut heap = BinomialHeap::new();
        assert!(heap.insert(10));
        assert!(heap.insert(20));
        assert!(!heap.insert(10));
        assert_eq!(heap.total_nodes(), 2);
        assert!(heap.validate_invariants().is_ok());
    }

    #[test]
    fn test_node_and_tree_counts() {
        let mut heap = BinomialHeap::new();
        let elements = [10, 20, 5, 7, 30, 15, 25, 40, 2, 8, 12, 18, 22];
        for &e in &elements {
            assert!(heap.insert(e));
        }

        assert_eq!(heap.total_nodes(), 13);
        assert!(heap.validate_invariants().is_ok());
        let info = heap.tree_count_info();
        assert_eq!(info.total_nodes_dec, 13);
        assert_eq!(info.total_nodes_bin, "1101");
        assert_eq!(info.tree_count_dec, 3);
        assert_eq!(info.tree_count_bin, "11");
        assert_eq!(info.degrees, vec![0, 2, 3]);
    }

    #[test]
    fn test_binomial_coefficient_distribution_i3() {
        let mut heap = BinomialHeap::new();
        for i in 1..=32 {
            assert!(heap.insert(i));
        }
        assert_eq!(heap.total_nodes(), 32);
        assert!(heap.validate_invariants().is_ok());
    }

    #[test]
    fn test_extract_min_order() {
        let mut heap = BinomialHeap::new();
        let mut vals = vec![42, 10, 5, 80, 1, 99, 13, 27, 3];
        for &v in &vals {
            assert!(heap.insert(v));
        }

        vals.sort();
        for expected in vals {
            assert!(heap.validate_invariants().is_ok());
            assert_eq!(heap.peek_min(), Some(expected));
            assert_eq!(heap.extract_min(), Some(expected));
        }
        assert!(heap.is_empty());
        assert_eq!(heap.extract_min(), None);
        assert!(heap.validate_invariants().is_ok());
    }

    #[test]
    fn test_delete_by_key() {
        let mut heap = BinomialHeap::new();
        let elements = [10, 20, 5, 7, 30, 15, 25, 40, 2, 8, 12, 18, 22];
        for &e in &elements {
            assert!(heap.insert(e));
        }

        assert_eq!(heap.total_nodes(), 13);
        assert!(heap.validate_invariants().is_ok());

        assert!(heap.delete(15));
        assert_eq!(heap.total_nodes(), 12);
        assert!(heap.search(15).is_null());
        assert!(heap.validate_invariants().is_ok());

        let min_val = heap.peek_min().unwrap();
        assert!(heap.delete(min_val));
        assert_eq!(heap.total_nodes(), 11);
        assert_ne!(heap.peek_min(), Some(min_val));
        assert!(heap.validate_invariants().is_ok());

        assert!(!heap.delete(9999));
        assert_eq!(heap.total_nodes(), 11);
        assert!(heap.validate_invariants().is_ok());
    }

    #[test]
    fn test_all_invariants_sequential_mutations() {
        let mut heap = BinomialHeap::new();
        for i in 1..=40 {
            assert!(heap.insert(i));
            assert!(heap.validate_invariants().is_ok());
        }

        for i in (1..=40).step_by(3) {
            assert!(heap.delete(i));
            assert!(heap.validate_invariants().is_ok());
        }

        while !heap.is_empty() {
            heap.extract_min();
            assert!(heap.validate_invariants().is_ok());
        }
    }

    #[test]
    fn test_unicode_minus_and_min_i32() {
        let mut heap = BinomialHeap::new();
        let parsed = parse_key("−2147483648").unwrap();
        assert_eq!(parsed, i32::MIN);
        assert!(heap.insert(parsed));
        assert_eq!(heap.peek_min(), Some(i32::MIN));
        assert!(heap.validate_invariants().is_ok());
        assert!(heap.delete(i32::MIN));
        assert!(heap.is_empty());
    }
}

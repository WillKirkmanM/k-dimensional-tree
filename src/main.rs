use std::cmp::Ordering;

/// A node in the K-D Tree.
#[derive(Debug)]
struct Node<const K: usize> {
    point: [f64; K],
    left: Option<Box<Node<K>>>,
    right: Option<Box<Node<K>>>,
}

impl<const K: usize> Node<K> {
    fn new(point: [f64; K]) -> Self {
        Self {
            point,
            left: None,
            right: None,
        }
    }
}

/// The K-D Tree structure.
/// K represents the number of dimensions (e.g., 2 for 2D, 3 for 3D).
#[derive(Debug)]
pub struct KdTree<const K: usize> {
    root: Option<Box<Node<K>>>,
}

impl<const K: usize> KdTree<K> {
    pub fn new() -> Self {
        Self { root: None }
    }

    /// Inserts a point into the tree.
    pub fn insert(&mut self, point: [f64; K]) {
        match self.root {
            Some(ref mut node) => Self::insert_recursive(node, point, 0),
            None => self.root = Some(Box::new(Node::new(point))),
        }
    }

    fn insert_recursive(node: &mut Box<Node<K>>, point: [f64; K], depth: usize) {
        let axis = depth % K;

        // Compare current point coordinate with node coordinate at the current axis
        match point[axis].partial_cmp(&node.point[axis]).unwrap_or(Ordering::Equal) {
            Ordering::Less => {
                match node.left {
                    Some(ref mut left_child) => Self::insert_recursive(left_child, point, depth + 1),
                    None => node.left = Some(Box::new(Node::new(point))),
                }
            }
            // By convention, equal goes right
            Ordering::Greater | Ordering::Equal => {
                match node.right {
                    Some(ref mut right_child) => Self::insert_recursive(right_child, point, depth + 1),
                    None => node.right = Some(Box::new(Node::new(point))),
                }
            }
        }
    }

    /// Finds the nearest neighbor to the target point.
    /// Returns None if the tree is empty.
    pub fn nearest(&self, target: &[f64; K]) -> Option<([f64; K], f64)> {
        self.root.as_ref().map(|root| {
            let mut best = (root.point, f64::INFINITY);
            Self::nearest_recursive(root, target, 0, &mut best);
            // Return (point, sqrt(squared_distance)) for actual distance
            (best.0, best.1.sqrt()) 
        })
    }

    fn nearest_recursive(
        node: &Node<K>,
        target: &[f64; K],
        depth: usize,
        best: &mut ([f64; K], f64),
    ) {
        let axis = depth % K;
        
        // 1. Calculate distance from target to current node
        let dist_sq = distance_squared(&node.point, target);
        if dist_sq < best.1 {
            *best = (node.point, dist_sq);
        }

        // 2. Determine which side to search first (the "near" side)
        let diff = target[axis] - node.point[axis];
        let (near, far) = if diff < 0.0 {
            (&node.left, &node.right)
        } else {
            (&node.right, &node.left)
        };

        // 3. Recursively search the near side
        if let Some(child) = near {
            Self::nearest_recursive(child, target, depth + 1, best);
        }

        // 4. Pruning Logic: Check if we need to search the "far" side.
        // If the distance from target to the splitting plane (diff^2) is 
        // greater than our current best distance, there can be no points 
        // on the far side closer than what we've already found.
        if diff * diff < best.1 {
            if let Some(child) = far {
                Self::nearest_recursive(child, target, depth + 1, best);
            }
        }
    }
}

/// Helper: Squared Euclidean distance
fn distance_squared<const K: usize>(a: &[f64; K], b: &[f64; K]) -> f64 {
    a.iter().zip(b.iter())
        .map(|(x, y)| (x - y).powi(2))
        .sum()
}

// --- Usage Example ---
fn main() {
    // Create a 2D Tree (K=2)
    let mut tree: KdTree<2> = KdTree::new();

    let points = [
        [2.0, 3.0],
        [5.0, 4.0],
        [9.0, 6.0],
        [4.0, 7.0],
        [8.0, 1.0],
        [7.0, 2.0],
    ];

    for p in points {
        tree.insert(p);
    }

    let target = [9.0, 2.0];
    if let Some((point, dist)) = tree.nearest(&target) {
        println!("Target: {:?}", target);
        println!("Nearest neighbor: {:?}", point);
        println!("Distance: {:.4}", dist);
    }
}
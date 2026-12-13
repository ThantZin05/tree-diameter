use std::collections::VecDeque;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// ------------------------------------------------------------
// Algorithm 1: Two BFS traversals
// Find the farthest node twice to calculate the diameter.
// ------------------------------------------------------------

fn bfs_farthest(graph: &[Vec<usize>], start: usize) -> (usize, usize) {
    let mut distances = vec![usize::MAX; graph.len()];
    let mut queue = VecDeque::new();

    distances[start] = 0;
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        for &neighbor in &graph[node] {
            if distances[neighbor] == usize::MAX {
                distances[neighbor] = distances[node] + 1;
                queue.push_back(neighbor);
            }
        }
    }

    let mut farthest_node = start;

    for node in 0..graph.len() {
        if distances[node] > distances[farthest_node] {
            farthest_node = node;
        }
    }

    (farthest_node, distances[farthest_node])
}

fn tree_diameter_bfs(graph: &[Vec<usize>]) -> usize {
    assert!(!graph.is_empty(), "The tree must not be empty");

    let (farthest_node, _) = bfs_farthest(graph, 0);
    let (_, diameter) = bfs_farthest(graph, farthest_node);

    diameter
}

// ------------------------------------------------------------
// Algorithm 2: Tree Dynamic Programming
// Find the two longest downward paths from each node.
// ------------------------------------------------------------

fn tree_diameter_dp(graph: &[Vec<usize>]) -> usize {
    assert!(!graph.is_empty(), "The tree must not be empty");

    let n = graph.len();
    let mut parent = vec![usize::MAX; n];
    let mut order = Vec::with_capacity(n);
    let mut stack = vec![0];

    parent[0] = 0;

    // Visit the tree and remember the order of the nodes.
    while let Some(node) = stack.pop() {
        order.push(node);

        for &neighbor in &graph[node] {
            if neighbor != parent[node] {
                parent[neighbor] = node;
                stack.push(neighbor);
            }
        }
    }

    let mut longest_down = vec![0; n];
    let mut diameter = 0;

    // Process the nodes from the bottom of the tree to the root.
    for &node in order.iter().rev() {
        let mut longest = 0;
        let mut second_longest = 0;

        for &neighbor in &graph[node] {
            if parent[neighbor] == node {
                let distance = longest_down[neighbor] + 1;

                if distance > longest {
                    second_longest = longest;
                    longest = distance;
                } else if distance > second_longest {
                    second_longest = distance;
                }
            }
        }

        longest_down[node] = longest;
        diameter = diameter.max(longest + second_longest);
    }

    diameter
}

// ------------------------------------------------------------
// Input parsing: first value is n, followed by n-1 edges.
// ------------------------------------------------------------

fn parse_input(input: &str) -> Vec<Vec<usize>> {
    let mut tokens = input.split_whitespace();

    let n: usize = tokens
        .next()
        .expect("Missing number of nodes")
        .parse()
        .expect("Invalid number of nodes");

    assert!(n > 0, "The tree must contain at least one node");

    let mut graph = vec![Vec::new(); n];

    for _ in 0..n - 1 {
        let a: usize = tokens
            .next()
            .expect("Missing edge")
            .parse()
            .expect("Invalid node");

        let b: usize = tokens
            .next()
            .expect("Missing edge")
            .parse()
            .expect("Invalid node");

        graph[a - 1].push(b - 1);
        graph[b - 1].push(a - 1);
    }

    graph
}

// ------------------------------------------------------------
// Benchmark: Each algorithm is measured 7 times per input file.
// The median measurement is reported.
// ------------------------------------------------------------

fn median_time<F>(mut algorithm: F, repetitions: usize) -> Duration
where
    F: FnMut() -> usize,
{
    assert!(repetitions > 0, "At least one measurement is required");

    // One warm-up run is not included in the measurements.
    std::hint::black_box(algorithm());

    let mut measurements = Vec::with_capacity(repetitions);

    for _ in 0..repetitions {
        let start = Instant::now();
        let result = algorithm();
        std::hint::black_box(result);
        measurements.push(start.elapsed());
    }

    measurements.sort_unstable();
    measurements[measurements.len() / 2]
}

fn find_input_files(directory: &Path) -> Vec<PathBuf> {
    let mut input_files = Vec::new();

    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Could not read {}: {}", directory.display(), error);
            return input_files;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();

                if path.extension().and_then(|extension| extension.to_str()) == Some("in")
                    && path.with_extension("out").exists()
                {
                    input_files.push(path);
                }
            }
            Err(error) => eprintln!("Could not read a directory entry: {}", error),
        }
    }

    input_files.sort();
    input_files
}

fn run_benchmark() {
    let repetitions = 7;
    let input_directory = Path::new("tests/inout");
    let input_files = find_input_files(input_directory);

    println!("Tree Diameter benchmark");
    println!("Measurements per algorithm: {}", repetitions);
    println!("Reported measurement: median of {} runs", repetitions);
    println!();

    if input_files.is_empty() {
        eprintln!(
            "No .in files found in {}. Check that the CSES test files have been downloaded.",
            input_directory.display()
        );
        return;
    }

    for (index, filename) in input_files.iter().enumerate() {
        let input_text = match fs::read_to_string(filename) {
            Ok(content) => content,
            Err(error) => {
                eprintln!("Could not read {}: {}", filename.display(), error);
                continue;
            }
        };

        let expected: usize = fs::read_to_string(filename.with_extension("out"))
            .expect("Could not read expected output")
            .trim()
            .parse()
            .expect("Invalid expected output");

        let graph = parse_input(&input_text);

        // Verify that both algorithms produce the expected answer.
        let bfs_result = tree_diameter_bfs(&graph);
        let dp_result = tree_diameter_dp(&graph);

        assert_eq!(
            bfs_result,
            expected,
            "BFS result is incorrect for {}",
            filename.display()
        );

        assert_eq!(
            dp_result,
            expected,
            "Tree DP result is incorrect for {}",
            filename.display()
        );

        // Benchmark both algorithms on the same input.
        let bfs_time = median_time(|| tree_diameter_bfs(&graph), repetitions);
        let dp_time = median_time(|| tree_diameter_dp(&graph), repetitions);

        let bfs_ms = bfs_time.as_secs_f64() * 1_000.0;
        let dp_ms = dp_time.as_secs_f64() * 1_000.0;

        let test_name = filename
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_else(|| "unknown".into());

        println!("Test case {}: {}", index + 1, test_name);
        println!("Number of nodes: {}", graph.len());
        println!("Tree diameter: {}", expected);
        println!("Two BFS traversals: {:.3} ms", bfs_ms);
        println!("Tree Dynamic Programming: {:.3} ms", dp_ms);
        println!();
    }
}

// ------------------------------------------------------------
// Main: benchmark mode
// ------------------------------------------------------------

// CESC Submission : https://cses.fi/problemset/result/19596899/

fn main() {
    if std::env::args().any(|argument| argument == "--benchmark") {
        run_benchmark();
        return;
    }

    let mut input = String::new();

    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let graph = parse_input(&input);
    let answer = tree_diameter_bfs(&graph);

    println!("{}", answer);
}

// ------------------------------------------------------------
// Unit tests for both algorithms and the input parser
// ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::{parse_input, tree_diameter_bfs, tree_diameter_dp};

    #[test]
    fn sample_input_returns_three() {
        let graph = parse_input("5\n1 2\n1 3\n3 4\n3 5\n");

        assert_eq!(tree_diameter_bfs(&graph), 3);
        assert_eq!(tree_diameter_dp(&graph), 3);
    }

    #[test]
    fn single_node_returns_zero() {
        let graph = parse_input("1\n");

        assert_eq!(tree_diameter_bfs(&graph), 0);
        assert_eq!(tree_diameter_dp(&graph), 0);
    }

    #[test]
    fn path_tree_returns_all_edges() {
        let graph = parse_input("5\n1 2\n2 3\n3 4\n4 5\n");

        assert_eq!(tree_diameter_bfs(&graph), 4);
        assert_eq!(tree_diameter_dp(&graph), 4);
    }

    #[test]
    fn star_tree_returns_two() {
        let graph = parse_input("5\n1 2\n1 3\n1 4\n1 5\n");

        assert_eq!(tree_diameter_bfs(&graph), 2);
        assert_eq!(tree_diameter_dp(&graph), 2);
    }

    #[test]
    fn two_nodes_return_one() {
        let graph = parse_input("2\n1 2\n");

        assert_eq!(tree_diameter_bfs(&graph), 1);
        assert_eq!(tree_diameter_dp(&graph), 1);
    }

    #[test]
    fn both_algorithms_agree_on_various_trees() {
        let test_cases = vec![
            "5\n1 2\n1 3\n3 4\n3 5\n",
            "6\n1 2\n2 3\n2 4\n4 5\n4 6\n",
            "7\n1 2\n1 3\n2 4\n2 5\n3 6\n3 7\n",
            "4\n1 2\n2 3\n3 4\n",
        ];

        for input in test_cases {
            let graph = parse_input(input);

            assert_eq!(tree_diameter_bfs(&graph), tree_diameter_dp(&graph));
        }
    }

    #[test]
    fn parser_reads_the_tree_edges() {
        let graph = parse_input("4\n1 2\n2 3\n2 4\n");

        assert_eq!(graph.len(), 4);
        assert_eq!(graph[0], vec![1]);
        assert_eq!(graph[1].len(), 3);
    }
}

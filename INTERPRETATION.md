# Deliverable 4 – Tree Diameter (CSES 1131)

## 1. Problem Description

The task is to find the diameter of a given tree. The diameter is the longest possible path between any two nodes in the tree.

The input contains `n` nodes and `n-1` edges. Each edge connects two nodes. We need to print the number of edges in the longest path.

For example, consider this tree:

```text
5
1 2
1 3
3 4
3 5
```

One of the longest paths is:

```text
2 -> 1 -> 3 -> 5
```

This path contains 3 edges, so the output is:

```text
3
```

The main challenge is finding the longest path without checking every possible pair of nodes. The solution also needs to handle large trees efficiently.

## 2. Algorithms

I implemented two different algorithms to solve this problem.

### Algorithm 1 – Two BFS Traversals

This is my main solution.

First, I use the `bfs_farthest()` function to start a BFS traversal from a given node. I use a queue to visit the nodes level by level and a `distances` vector to store the distance from the starting node.

After visiting all reachable nodes, the function finds and returns the node with the largest distance, together with that distance.

The `tree_diameter_bfs()` function performs this process twice. It first starts from node 0 and finds a farthest node. Then it starts another BFS from that node. The largest distance found in the second traversal is the tree diameter.

I used BFS because it visits the nodes in increasing order of distance from the starting node. This makes it possible to find the farthest node in a tree.

### Algorithm 2 – Tree Dynamic Programming

The second algorithm uses an iterative tree dynamic programming approach.

First, I traverse the tree from node 0 and store the visiting order in the `order` vector. I also use the `parent` vector to remember the parent of each node.

After that, I process the nodes in reverse order. This means that the child nodes are processed before their parent nodes.

For each node, I find the two longest paths that go down through its children. The `longest_down` vector stores the longest path from a node to one of its descendants.

The sum of the two longest downward paths gives a path that passes through the current node. I compare this value with the best diameter found so far and keep the largest one.

I implemented this approach iteratively instead of using recursive function calls. This avoids relying on deep recursion when the tree contains many nodes.

## 3. Correctness

Both algorithms calculate the longest path in the tree.

In the BFS algorithm, the first traversal finds one of the farthest nodes from the starting node. Starting a second BFS from this node gives the distance to the other end of a diameter. The largest distance from the second traversal is therefore the tree diameter.

In the dynamic programming algorithm, each node stores the longest downward path through its children. By checking the two longest paths at every node, the algorithm considers the longest path that passes through that node. Taking the maximum over all nodes gives the diameter.

I also added unit tests to check the example tree, a tree with only one node, a path-shaped tree, a star-shaped tree, a tree with two nodes, and different tree structures. The tests also compare the results of both algorithms.

## 4. Time and Space Complexity

Let `n` be the number of nodes in the tree.

- Two BFS traversals: O(n) time because each traversal visits every node and edge. The total time remains O(n).
- Tree Dynamic Programming: O(n) time because the tree is traversed to build the order and then processed once in reverse order.
- Space complexity: O(n) for both algorithms. The adjacency list stores the tree, and the algorithms also use vectors and a queue or stack to store information about the nodes.

Both algorithms are suitable for the maximum input size of 200,000 nodes.

## 5. Benchmark Results

I tested both algorithms using all 18 CSES test inputs provided in the template.

Each algorithm was measured seven times for every test case, after one warm-up run. I used the median execution time to reduce the effect of temporary variations in execution time.

The benchmark results were:

**Test case 1**
- Input file: `1.in`
- Number of nodes: 10
- Tree diameter: 9
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 2**
- Input file: `10.in`
- Number of nodes: 200,000
- Tree diameter: 50
- Two BFS traversals: 52.547 ms
- Tree Dynamic Programming: 39.844 ms

**Test case 3**
- Input file: `11.in`
- Number of nodes: 2
- Tree diameter: 1
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 4**
- Input file: `12.in`
- Number of nodes: 1
- Tree diameter: 0
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 5**
- Input file: `13.in`
- Number of nodes: 10
- Tree diameter: 6
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 6**
- Input file: `14.in`
- Number of nodes: 3
- Tree diameter: 2
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 7**
- Input file: `15.in`
- Number of nodes: 5
- Tree diameter: 3
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 8**
- Input file: `16.in`
- Number of nodes: 200,000
- Tree diameter: 2
- Two BFS traversals: 4.580 ms
- Tree Dynamic Programming: 3.785 ms

**Test case 9**
- Input file: `17.in`
- Number of nodes: 5
- Tree diameter: 3
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 10**
- Input file: `18.in`
- Number of nodes: 200,000
- Tree diameter: 199,999
- Two BFS traversals: 75.038 ms
- Tree Dynamic Programming: 49.294 ms

**Test case 11**
- Input file: `2.in`
- Number of nodes: 10
- Tree diameter: 9
- Two BFS traversals: 0.001 ms
- Tree Dynamic Programming: 0.001 ms

**Test case 12**
- Input file: `3.in`
- Number of nodes: 10
- Tree diameter: 6
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 13**
- Input file: `4.in`
- Number of nodes: 10
- Tree diameter: 7
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 14**
- Input file: `5.in`
- Number of nodes: 10
- Tree diameter: 5
- Two BFS traversals: 0.000 ms
- Tree Dynamic Programming: 0.000 ms

**Test case 15**
- Input file: `6.in`
- Number of nodes: 200,000
- Tree diameter: 199,999
- Two BFS traversals: 77.419 ms
- Tree Dynamic Programming: 49.684 ms

**Test case 16**
- Input file: `7.in`
- Number of nodes: 200,000
- Tree diameter: 89,189
- Two BFS traversals: 63.453 ms
- Tree Dynamic Programming: 49.408 ms

**Test case 17**
- Input file: `8.in`
- Number of nodes: 200,000
- Tree diameter: 57,249
- Two BFS traversals: 64.655 ms
- Tree Dynamic Programming: 50.589 ms

**Test case 18**
- Input file: `9.in`
- Number of nodes: 200,000
- Tree diameter: 101
- Two BFS traversals: 65.376 ms
- Tree Dynamic Programming: 44.666 ms

The results show that both algorithms were very fast on the smaller test cases. Their execution times were too short to show a meaningful difference at three decimal places. A displayed value of 0.000 ms does not mean that execution took no time.

The larger test cases give a better comparison. In the seven test cases containing 200,000 nodes, Tree Dynamic Programming had a lower median time than the two BFS traversals. The median was 49.408 ms for Tree Dynamic Programming and 64.655 ms for the two BFS traversals.

One possible reason for this difference is that the BFS approach performs two complete traversals of the tree, while the dynamic programming approach builds the traversal order once and processes the nodes in reverse order.

The test files appear in alphabetical filename order in the benchmark output. For example, `10.in` appears before `2.in`. This does not change the test results; it is only the order in which the filenames are displayed.

These results depend on the input and the hardware used for testing. They should therefore be treated as measurements from my machine rather than universal performance results.

## 6. Conclusion

In this deliverable, I implemented two different approaches for finding the diameter of a tree.

The two BFS traversals are my main solution because they provide a straightforward way to find the longest path in a tree. The Tree Dynamic Programming approach provides another way to solve the same problem and allows me to compare their performance.

Both algorithms produced the expected results in my tests. In the larger test cases, the dynamic programming implementation had a lower median execution time in my benchmark. Through this implementation, I gained a better understanding of tree traversal, BFS and dynamic programming on trees.

// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use graph_coloring_rs::chromatic::chromatic_number_exact;
    use graph_coloring_rs::graph::Graph;
    use graph_coloring_rs::greedy::greedy_coloring;
    let mut g = Graph::new(4);
    for (a, b) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
        g.add_edge(a, b);
    }
    assert!(greedy_coloring(&g).is_valid(&g));
    assert_eq!(chromatic_number_exact(&g), 4);
}

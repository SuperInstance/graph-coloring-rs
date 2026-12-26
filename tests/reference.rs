//! Against trying every assignment on small random graphs, and bad input.
use graph_coloring_rs::backtrack::backtrack_coloring;
use graph_coloring_rs::chromatic::*;
use graph_coloring_rs::dsatur::dsatur_coloring;
use graph_coloring_rs::graph::{Coloring, Graph};
use graph_coloring_rs::greedy::greedy_coloring_with_order;
use graph_coloring_rs::welsh_powell::welsh_powell_coloring;

fn brute(n: usize, edges: &[(usize, usize)]) -> usize {
    (0..=n)
        .find(|&k| {
            (0..k.pow(n as u32)).any(|code| {
                let c = |v: usize| code / k.pow(v as u32) % k;
                edges.iter().all(|&(a, b)| c(a) != c(b))
            })
        })
        .unwrap()
}

#[test]
fn bounds_and_exact_agree_with_brute_force() {
    let mut seed = 7u64;
    let mut next = move |m: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % m
    };
    for _ in 0..600 {
        let n = next(8) as usize;
        let density = next(10);
        let mut g = Graph::new(n);
        let mut edges = Vec::new();
        for a in 0..n {
            for b in a + 1..n {
                if next(10) < density {
                    g.add_edge(a, b);
                    edges.push((a, b));
                }
            }
        }
        let chi = brute(n, &edges);
        assert_eq!(chromatic_number_exact(&g), chi, "{n} {edges:?}");
        assert!(chromatic_lower_bound(&g) <= chi, "{n} {edges:?}");
        assert!(chromatic_upper_bound(&g) >= chi, "{n} {edges:?}");
        for c in [dsatur_coloring(&g), welsh_powell_coloring(&g)] {
            assert!(c.is_valid(&g) && c.num_colors() >= chi);
        }
    }
}

#[test]
fn upper_bound_looks_at_each_component() {
    let mut g = Graph::new(4);
    g.add_edge(0, 1);
    g.add_edge(1, 2);
    g.add_edge(0, 2);
    assert_eq!(chromatic_upper_bound(&g), 3);
}

#[test]
fn partial_or_odd_orders_still_colour_every_vertex() {
    let g = Graph::path(4);
    assert!(greedy_coloring_with_order(&g, vec![1, 1, 99]).is_valid(&g));
}

#[test]
fn colourings_of_the_wrong_size_are_not_valid() {
    let g = Graph::path(3);
    assert!(!Coloring::new(vec![0]).is_valid(&g));
    assert!(!Coloring::new(vec![0, 1, 0, 1]).is_valid(&g));
    assert_eq!(Coloring::new(vec![usize::MAX, 5, 5]).num_colors(), 2);
}

#[test]
fn large_and_dense_graphs_finish() {
    let g = Graph::path(200_000);
    assert!(backtrack_coloring(&g, 2).is_some());
    assert_eq!(chromatic_number_exact(&Graph::complete(13)), 13);
}

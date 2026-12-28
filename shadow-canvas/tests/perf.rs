//! Performance guard for the 500-node canvas workload (issue #125).

use shadow_canvas::prelude::{hit_test_topmost, route, Dir, Rect};
use std::time::{Duration, Instant};

#[test]
fn hit_test_and_routing_over_500_nodes_stay_fast() {
    let nodes: Vec<(String, Rect)> = (0..500)
        .map(|i| {
            (
                format!("node-{i}"),
                Rect::new((i % 25) as f64 * 120.0, (i / 25) as f64 * 90.0, 100.0, 60.0),
            )
        })
        .collect();
    let obstacles: Vec<Rect> = (0..50)
        .map(|i| {
            Rect::new(
                (i % 10) as f64 * 300.0,
                (i / 10) as f64 * 400.0,
                80.0,
                80.0,
            )
        })
        .collect();

    let start = Instant::now();
    let mut hits = 0;
    for (_, r) in &nodes {
        let p = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        if hit_test_topmost(&nodes, p).is_some() {
            hits += 1;
        }
    }
    assert_eq!(hits, 500);

    let mut routes = 0;
    for i in 0..200 {
        let a = &nodes[i];
        let b = &nodes[(i * 7 + 13) % nodes.len()];
        let from = (a.1.x, a.1.y + a.1.h / 2.0);
        let to = (b.1.x, b.1.y + b.1.h / 2.0);
        let pts = route(from, Dir::Right, to, Dir::Left, &obstacles);
        assert!(!pts.is_empty());
        routes += 1;
    }
    assert_eq!(routes, 200);

    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(2),
        "hit-test + routing pass over 500 nodes took {elapsed:?}"
    );
}

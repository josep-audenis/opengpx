//! Routing tests on small synthetic graphs (M1.2), through the public API only.

// Test helpers outside #[test] fns are not covered by clippy.toml's allow-unwrap-in-tests.
#![allow(clippy::unwrap_used)]

use opengpx_core::geo::{LatLon, haversine_m, polyline_length_m};
use opengpx_core::graph::{Dir, Graph, GraphBuilder, NodeId};
use opengpx_core::profile::Profile;
use opengpx_core::route::{Endpoint, RouteError, route, snap};

const BOTH: u32 = 0; // both directions, factor 1
const ONEWAY: u32 = 1; // forward only, factor 1
const FORBIDDEN: u32 = 2; // no direction
const COSTLY: u32 = 3; // both directions, factor 3
const RADIUS: f64 = 1_000.0;

fn p(lat: f64, lon: f64) -> LatLon {
    LatLon::new(lat, lon).unwrap()
}

fn profile() -> Profile {
    Profile::new(vec![
        [Some(1.0), Some(1.0)],
        [Some(1.0), None],
        [None, None],
        [Some(3.0), Some(3.0)],
    ])
    .unwrap()
}

/// Builds a graph from node coordinates and `(a, b, tag_set)` segments.
fn graph(nodes: &[LatLon], segments: &[(NodeId, NodeId, u32)]) -> Graph {
    let mut g = GraphBuilder::new();
    for &n in nodes {
        g.add_node(n).unwrap();
    }
    for &(a, b, t) in segments {
        g.add_segment(a, b, &[], t).unwrap();
    }
    g.build()
}

// A — B on a parallel, ~84 m apart at 41° N; C to the north of both.
fn a() -> LatLon {
    p(41.0, 2.0)
}
fn b() -> LatLon {
    p(41.0, 2.001)
}
fn c() -> LatLon {
    p(41.0005, 2.0005)
}

#[test]
fn trivial_path() {
    let g = graph(&[a(), b()], &[(0, 1, BOTH)]);
    let r = route(&g, &profile(), a(), b(), RADIUS).unwrap();
    assert_eq!(r.geometry, vec![a(), b()]);
    assert_eq!(r.length_m, haversine_m(a(), b()));
    assert_eq!(r.cost, r.length_m);
}

#[test]
fn start_equal_to_end() {
    let g = graph(&[a(), b()], &[(0, 1, BOTH)]);
    let mid = p(41.0, 2.0005);
    let r = route(&g, &profile(), mid, mid, RADIUS).unwrap();
    assert_eq!(r.cost, 0.0);
    assert_eq!(r.length_m, 0.0);
    assert_eq!(r.geometry.len(), 1);
}

#[test]
fn disconnected_graph_has_no_route() {
    let far_a = p(41.002, 2.0);
    let far_b = p(41.002, 2.001);
    let g = graph(&[a(), b(), far_a, far_b], &[(0, 1, BOTH), (2, 3, BOTH)]);
    assert_eq!(
        route(&g, &profile(), a(), far_b, RADIUS),
        Err(RouteError::NoRoute)
    );
}

#[test]
fn oneway_in_each_direction() {
    let g = graph(&[a(), b()], &[(0, 1, ONEWAY)]);
    assert!(route(&g, &profile(), a(), b(), RADIUS).is_ok());
    assert_eq!(
        route(&g, &profile(), b(), a(), RADIUS),
        Err(RouteError::NoRoute)
    );

    // With a two-way detour B → C → A, going against the oneway takes the detour.
    let g = graph(
        &[a(), b(), c()],
        &[(0, 1, ONEWAY), (1, 2, BOTH), (2, 0, BOTH)],
    );
    let r = route(&g, &profile(), b(), a(), RADIUS).unwrap();
    assert_eq!(r.geometry, vec![b(), c(), a()]);
    let r = route(&g, &profile(), a(), b(), RADIUS).unwrap();
    assert_eq!(r.geometry, vec![a(), b()]);
}

#[test]
fn oneway_on_the_same_segment_goes_around() {
    // Start at 75 % and end at 25 % of a forward-only segment: must loop B → C → A.
    let g = graph(
        &[a(), b(), c()],
        &[(0, 1, ONEWAY), (1, 2, BOTH), (2, 0, BOTH)],
    );
    let s = p(41.0, 2.00075);
    let e = p(41.0, 2.00025);
    let r = route(&g, &profile(), s, e, RADIUS).unwrap();
    assert_eq!(r.geometry.len(), 5, "{:?}", r.geometry);
    assert_eq!(r.geometry[1], b());
    assert_eq!(r.geometry[2], c());
    assert_eq!(r.geometry[3], a());
    // The other way round is direct.
    let r = route(&g, &profile(), e, s, RADIUS).unwrap();
    assert_eq!(r.geometry.len(), 2);
}

#[test]
fn forbidden_edge_is_avoided() {
    let g = graph(
        &[a(), b(), c()],
        &[(0, 1, FORBIDDEN), (0, 2, BOTH), (2, 1, BOTH)],
    );
    let r = route(&g, &profile(), a(), b(), RADIUS).unwrap();
    assert_eq!(r.geometry, vec![a(), c(), b()]);
}

#[test]
fn forbidden_only_connection_gives_no_route() {
    let d = p(40.9995, 2.0005);
    // A — B is forbidden; A — C and D — B are usable but do not connect.
    let g = graph(
        &[a(), b(), c(), d],
        &[(0, 1, FORBIDDEN), (0, 2, BOTH), (3, 1, BOTH)],
    );
    assert_eq!(
        route(&g, &profile(), a(), b(), RADIUS),
        Err(RouteError::NoRoute)
    );
}

#[test]
fn cost_factor_beats_distance() {
    let g = graph(
        &[a(), b(), c()],
        &[(0, 1, COSTLY), (0, 2, BOTH), (2, 1, BOTH)],
    );
    let r = route(&g, &profile(), a(), b(), RADIUS).unwrap();
    assert_eq!(r.geometry, vec![a(), c(), b()]);
    assert!(r.length_m > haversine_m(a(), b()));
    assert!(r.cost < 3.0 * haversine_m(a(), b()));
}

#[test]
fn snaps_to_the_middle_of_an_edge() {
    let far_b = p(41.0, 2.002); // ~168 m long segment
    let g = graph(&[a(), far_b], &[(0, 1, BOTH)]);
    let q = p(41.0003, 2.001); // ~33 m north of the midpoint
    let s = snap(&g, &profile(), q, RADIUS).unwrap();
    assert!((s.point.lon() - 2.001).abs() < 1e-9, "{:?}", s.point);
    assert!((s.point.lat() - 41.0).abs() < 1e-9, "{:?}", s.point);
    assert!((s.distance_m - 33.36).abs() < 0.1, "{}", s.distance_m);
    let half = haversine_m(a(), far_b) / 2.0;
    assert!((s.along_m - half).abs() < 0.01, "{} vs {half}", s.along_m);

    let r = route(&g, &profile(), q, far_b, RADIUS).unwrap();
    assert_eq!(r.geometry, vec![s.point, far_b]);
    assert!((r.length_m - half).abs() < 0.01);
}

#[test]
fn no_snap_outside_radius_or_on_forbidden_ways() {
    let g = graph(&[a(), b()], &[(0, 1, BOTH)]);
    let far = p(41.1, 2.0);
    assert_eq!(
        route(&g, &profile(), far, b(), 50.0),
        Err(RouteError::NoSnap(Endpoint::Start))
    );
    assert_eq!(
        route(&g, &profile(), a(), far, 50.0),
        Err(RouteError::NoSnap(Endpoint::End))
    );

    let g = graph(&[a(), b()], &[(0, 1, FORBIDDEN)]);
    assert!(snap(&g, &profile(), a(), RADIUS).is_none());
}

#[test]
fn geometry_follows_via_points_in_travel_direction() {
    let (v1, v2) = (p(41.0002, 2.0003), p(41.0002, 2.0007));
    let mut g = GraphBuilder::new();
    let na = g.add_node(a()).unwrap();
    let nb = g.add_node(b()).unwrap();
    g.add_segment(na, nb, &[v1, v2], BOTH).unwrap();
    let g = g.build();

    let r = route(&g, &profile(), b(), a(), RADIUS).unwrap();
    assert_eq!(r.geometry, vec![b(), v2, v1, a()]);
    assert_eq!(r.length_m, polyline_length_m(&[b(), v2, v1, a()]));
}

// ---------------------------------------------------------------------------
// Property test: A* (library) against an independent O(V²) Dijkstra oracle.
// ---------------------------------------------------------------------------

/// SplitMix64: tiny deterministic PRNG, so failures are reproducible by seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn point(&mut self) -> LatLon {
        p(41.0 + self.unit() * 0.01, 2.0 + self.unit() * 0.01)
    }
}

/// Node-to-node cheapest cost, scanning all nodes each step (no heap, no heuristic).
fn oracle(g: &Graph, profile: &Profile, from: NodeId, to: NodeId) -> Option<f64> {
    let n = g.node_count();
    let mut dist = vec![f64::INFINITY; n];
    let mut done = vec![false; n];
    dist[from as usize] = 0.0;
    loop {
        let u = (0..n)
            .filter(|&i| !done[i] && dist[i].is_finite())
            .min_by(|&x, &y| dist[x].total_cmp(&dist[y]))?;
        if u == to as usize {
            return Some(dist[u]);
        }
        done[u] = true;
        for e in g.outgoing(u as NodeId) {
            let seg = g.segment(e.segment).unwrap();
            if let Some(f) = profile.factor(seg.tag_set, e.dir) {
                let v = g.target(e).unwrap() as usize;
                dist[v] = dist[v].min(dist[u] + seg.length_m * f);
            }
        }
    }
}

#[test]
fn astar_matches_dijkstra_on_random_graphs() {
    let mut rng = Rng(0x0123_4567_89AB_CDEF);
    let (mut checked, mut reachable) = (0, 0);
    let mut graphs = 0;
    while graphs < 1_000 {
        let seed = rng.next();
        let mut r = Rng(seed);

        let n = 2 + r.below(20) as usize;
        let mut b = GraphBuilder::new();
        for _ in 0..n {
            b.add_node(r.point()).unwrap();
        }
        for _ in 0..r.below(3 * n as u64) {
            let (x, y) = (r.below(n as u64) as NodeId, r.below(n as u64) as NodeId);
            let via: Vec<LatLon> = (0..r.below(3)).map(|_| r.point()).collect();
            b.add_segment(x, y, &via, r.below(4) as u32).unwrap();
        }
        let g = b.build();
        let rules = (0..4)
            .map(|_| {
                let mut f = || (r.unit() > 0.3).then(|| 1.0 + r.unit() * 3.0);
                [f(), f()]
            })
            .collect();
        let profile = Profile::new(rules).unwrap();

        // Endpoints: nodes touching at least one segment the profile can use, so the
        // snap lands exactly on the node.
        let usable: Vec<NodeId> = (0..n as NodeId)
            .filter(|&v| {
                g.outgoing(v).any(|e| {
                    let s = g.segment(e.segment).unwrap();
                    profile.factor(s.tag_set, Dir::Forward).is_some()
                        || profile.factor(s.tag_set, Dir::Backward).is_some()
                })
            })
            .collect();
        if usable.is_empty() {
            continue;
        }
        graphs += 1;
        for _ in 0..5 {
            let from = usable[r.below(usable.len() as u64) as usize];
            let to = usable[r.below(usable.len() as u64) as usize];
            let got = route(
                &g,
                &profile,
                g.node(from).unwrap(),
                g.node(to).unwrap(),
                1e7,
            );
            let want = oracle(&g, &profile, from, to);
            match (want, &got) {
                (Some(c), Ok(rt)) => {
                    assert_eq!(rt.cost, c, "seed {seed:#x}: {from} -> {to}");
                    reachable += 1;
                }
                (None, Err(RouteError::NoRoute)) => {}
                _ => panic!("seed {seed:#x}: {from} -> {to}: oracle {want:?}, A* {got:?}"),
            }
            checked += 1;
        }
    }
    // Guard against a generator that only produces trivial cases.
    assert!(
        reachable > checked / 4,
        "{reachable} reachable of {checked}"
    );
}

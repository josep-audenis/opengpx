//! Snapping, point-to-point A* search and route geometry reconstruction.
//!
//! Start and end points are snapped onto the nearest usable segment. The search then
//! runs from that point on the segment, not from the nearest node.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fmt;

use crate::geo::{LatLon, haversine_m, polyline_length_m};
use crate::graph::{Dir, Graph, HalfEdge, NodeId, SegmentId};
use crate::profile::Profile;

/// Shrinks the heuristic slightly so float rounding can never make it overestimate.
const HEURISTIC_SLACK: f64 = 1.0 - 1e-9;

/// A point projected onto a segment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snap {
    pub segment: SegmentId,
    /// Distance from the segment's `a` node along its geometry, in metres.
    pub along_m: f64,
    /// The projected point (on the segment).
    pub point: LatLon,
    /// Distance from the query point to `point`, in metres.
    pub distance_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// Sum of `length × cost factor`, the quantity the search minimises.
    pub cost: f64,
    /// Length of `geometry`, in metres.
    pub length_m: f64,
    /// From the snapped start to the snapped end, consecutive duplicates removed.
    pub geometry: Vec<LatLon>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endpoint {
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// No segment usable by the profile within the snapping radius.
    NoSnap(Endpoint),
    /// The end cannot be reached from the start with this profile.
    NoRoute,
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RouteError::NoSnap(Endpoint::Start) => write!(f, "no usable path near the start"),
            RouteError::NoSnap(Endpoint::End) => write!(f, "no usable path near the end"),
            RouteError::NoRoute => write!(f, "no route between start and end"),
        }
    }
}

impl std::error::Error for RouteError {}

/// Cumulative distance from the first point, per point.
fn cumulative_m(points: &[LatLon]) -> Vec<f64> {
    let mut cum = Vec::with_capacity(points.len());
    let mut total = 0.0;
    cum.push(total);
    for w in points.windows(2) {
        total += haversine_m(w[0], w[1]);
        cum.push(total);
    }
    cum
}

/// Nearest point on any segment the profile can travel in at least one direction.
///
/// Ties keep the lowest segment id, so the result is deterministic.
pub fn snap(graph: &Graph, profile: &Profile, at: LatLon, max_distance_m: f64) -> Option<Snap> {
    // shortcut: scans every segment, O(segments); add a per-tile grid index in M1.3.
    let cos_lat = libm::cos(at.lat().to_radians());
    let xy = |p: LatLon| ((p.lon() - at.lon()) * cos_lat, p.lat() - at.lat());

    let mut best: Option<Snap> = None;
    for (id, seg) in (0u32..).zip(graph.segments()) {
        if !profile.allows(seg.tag_set) {
            continue;
        }
        let pts = graph.segment_points(id);
        let cum = cumulative_m(&pts);
        let pieces = pts.len().saturating_sub(1);
        for i in 0..pieces {
            let (p0, p1) = (pts[i], pts[i + 1]);
            let ((x0, y0), (x1, y1)) = (xy(p0), xy(p1));
            let (dx, dy) = (x1 - x0, y1 - y0);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 0.0 {
                (-(x0 * dx + y0 * dy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };

            let (point, along_m) = if t <= 0.0 {
                (p0, cum[i])
            } else if t >= 1.0 {
                // Exact segment length at the far end, so "at node b" compares equal.
                (
                    p1,
                    if i + 1 == pieces {
                        seg.length_m
                    } else {
                        cum[i + 1]
                    },
                )
            } else {
                let lat = p0.lat() + t * (p1.lat() - p0.lat());
                let lon = p0.lon() + t * (p1.lon() - p0.lon());
                let Ok(q) = LatLon::new(lat, lon) else {
                    continue;
                };
                (q, cum[i] + haversine_m(p0, q))
            };
            let distance_m = haversine_m(at, point);
            if best.is_none_or(|b| distance_m < b.distance_m) {
                best = Some(Snap {
                    segment: id,
                    along_m: along_m.clamp(0.0, seg.length_m),
                    point,
                    distance_m,
                });
            }
        }
    }
    best.filter(|b| b.distance_m <= max_distance_m)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Parent {
    Unreached,
    /// Reached from the start snap, travelling the start segment in this direction.
    Start(Dir),
    Edge(HalfEdge),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Arrival {
    /// Start and end on the same segment, travelled in this direction.
    Direct(Dir),
    /// From `node` onto the end segment, travelled in this direction.
    Node(NodeId, Dir),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry {
    f: f64,
    g: f64,
    node: u32,
}

impl Eq for Entry {}

impl Ord for Entry {
    // BinaryHeap is a max-heap: the "greatest" entry is the lowest f, then lowest node id.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f
            .total_cmp(&self.f)
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Cost to travel along `seg` from position `from_m` to `to_m` in `dir`, or `None` if
/// the profile forbids that direction. Zero-length moves are always allowed (you are
/// already there).
fn partial_cost(
    profile: &Profile,
    graph: &Graph,
    seg: SegmentId,
    from_m: f64,
    to_m: f64,
    dir: Dir,
) -> Option<f64> {
    let s = graph.segment(seg)?;
    let d = (to_m - from_m).abs();
    if d == 0.0 {
        return Some(0.0);
    }
    profile.factor(s.tag_set, dir).map(|f| d * f)
}

/// Fastest route under `profile` from `from` to `to` (A*, ADR-0004).
pub fn route(
    graph: &Graph,
    profile: &Profile,
    from: LatLon,
    to: LatLon,
    max_snap_m: f64,
) -> Result<Route, RouteError> {
    let start =
        snap(graph, profile, from, max_snap_m).ok_or(RouteError::NoSnap(Endpoint::Start))?;
    let end = snap(graph, profile, to, max_snap_m).ok_or(RouteError::NoSnap(Endpoint::End))?;
    let (Some(s_seg), Some(e_seg)) = (graph.segment(start.segment), graph.segment(end.segment))
    else {
        return Err(RouteError::NoRoute);
    };

    let n = graph.node_count();
    let target = n; // virtual node for the end point
    let mut dist = vec![f64::INFINITY; n + 1];
    let mut parent = vec![Parent::Unreached; n];
    let mut arrival: Option<Arrival> = None;
    let mut heap = BinaryHeap::new();

    let h_factor = profile.min_factor() * HEURISTIC_SLACK;
    let h = |node: usize| {
        graph
            .node(node as NodeId)
            .map_or(0.0, |p| haversine_m(p, end.point) * h_factor)
    };

    // Leaving the start: towards a (backward) and towards b (forward).
    for (node, to_m, dir) in [
        (s_seg.a, 0.0, Dir::Backward),
        (s_seg.b, s_seg.length_m, Dir::Forward),
    ] {
        if let Some(g) = partial_cost(profile, graph, start.segment, start.along_m, to_m, dir) {
            let i = node as usize;
            if g < dist[i] {
                dist[i] = g;
                parent[i] = Parent::Start(dir);
                heap.push(Entry {
                    f: g + h(i),
                    g,
                    node,
                });
            }
        }
    }
    // Start and end on the same segment.
    let direct_dir = if end.along_m >= start.along_m {
        Dir::Forward
    } else {
        Dir::Backward
    };
    if start.segment == end.segment
        && let Some(g) = partial_cost(
            profile,
            graph,
            start.segment,
            start.along_m,
            end.along_m,
            direct_dir,
        )
    {
        let dir = direct_dir;
        dist[target] = g;
        arrival = Some(Arrival::Direct(dir));
        heap.push(Entry {
            f: g,
            g,
            node: target as u32,
        });
    }
    // Entering the end segment from its endpoints.
    let mut entries = Vec::with_capacity(2);
    for (node, from_m, dir) in [
        (e_seg.a, 0.0, Dir::Forward),
        (e_seg.b, e_seg.length_m, Dir::Backward),
    ] {
        if let Some(c) = partial_cost(profile, graph, end.segment, from_m, end.along_m, dir) {
            entries.push((node, c, dir));
        }
    }

    let mut found = false;
    while let Some(Entry { g, node, .. }) = heap.pop() {
        let u = node as usize;
        if u == target {
            found = true;
            break;
        }
        if g > dist[u] {
            continue; // stale entry
        }
        for edge in graph.outgoing(node) {
            let (Some(seg), Some(v)) = (graph.segment(edge.segment), graph.target(edge)) else {
                continue;
            };
            let Some(factor) = profile.factor(seg.tag_set, edge.dir) else {
                continue;
            };
            let ng = g + seg.length_m * factor;
            let vi = v as usize;
            if ng < dist[vi] {
                dist[vi] = ng;
                parent[vi] = Parent::Edge(edge);
                heap.push(Entry {
                    f: ng + h(vi),
                    g: ng,
                    node: v,
                });
            }
        }
        for &(entry_node, c, dir) in &entries {
            let ng = g + c;
            if entry_node == node && ng < dist[target] {
                dist[target] = ng;
                arrival = Some(Arrival::Node(node, dir));
                heap.push(Entry {
                    f: ng,
                    g: ng,
                    node: target as u32,
                });
            }
        }
    }
    let (true, Some(arrival)) = (found, arrival) else {
        return Err(RouteError::NoRoute);
    };

    let geometry = reconstruct(graph, &parent, &start, &end, arrival).ok_or(RouteError::NoRoute)?;
    Ok(Route {
        cost: dist[target],
        length_m: polyline_length_m(&geometry),
        geometry,
    })
}

/// Vertices of `seg` strictly between `from_m` and `to_m`, in travel order.
fn interior(graph: &Graph, seg: SegmentId, from_m: f64, to_m: f64) -> Vec<LatLon> {
    let pts = graph.segment_points(seg);
    let cum = cumulative_m(&pts);
    let (lo, hi) = if from_m <= to_m {
        (from_m, to_m)
    } else {
        (to_m, from_m)
    };
    let mut out: Vec<LatLon> = pts
        .iter()
        .zip(&cum)
        .filter(|&(_, &d)| d > lo && d < hi)
        .map(|(&p, _)| p)
        .collect();
    if from_m > to_m {
        out.reverse();
    }
    out
}

fn reconstruct(
    graph: &Graph,
    parent: &[Parent],
    start: &Snap,
    end: &Snap,
    arrival: Arrival,
) -> Option<Vec<LatLon>> {
    let mut geom = vec![start.point];
    match arrival {
        Arrival::Direct(_) => {
            geom.extend(interior(graph, start.segment, start.along_m, end.along_m))
        }
        Arrival::Node(last, end_dir) => {
            // Walk back from `last` to the start.
            let mut edges = Vec::new();
            let mut node = last;
            let start_dir = loop {
                match *parent.get(node as usize)? {
                    Parent::Start(dir) => break dir,
                    Parent::Edge(e) => {
                        edges.push(e);
                        let s = graph.segment(e.segment)?;
                        node = if e.dir == Dir::Forward { s.a } else { s.b };
                    }
                    Parent::Unreached => return None,
                }
            };
            edges.reverse();

            let s_seg = graph.segment(start.segment)?;
            let (first_node, to_m) = match start_dir {
                Dir::Forward => (s_seg.b, s_seg.length_m),
                Dir::Backward => (s_seg.a, 0.0),
            };
            geom.extend(interior(graph, start.segment, start.along_m, to_m));
            geom.push(graph.node(first_node)?);

            for e in edges {
                let mut pts = graph.segment_points(e.segment);
                if e.dir == Dir::Backward {
                    pts.reverse();
                }
                geom.extend(pts.into_iter().skip(1));
            }

            let e_seg = graph.segment(end.segment)?;
            let from_m = match end_dir {
                Dir::Forward => 0.0,
                Dir::Backward => e_seg.length_m,
            };
            geom.extend(interior(graph, end.segment, from_m, end.along_m));
        }
    }
    geom.push(end.point);
    geom.dedup();
    Some(geom)
}

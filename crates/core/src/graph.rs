//! In-memory routing graph in CSR (compressed sparse row) form.
//!
//! Every way segment is stored once, undirected, with its full geometry. Adjacency lists
//! hold *half-edges* (`segment << 1 | direction`), one per direction, so the profile (not
//! the data) decides which directions are usable (ADR-0012).

use std::fmt;
use std::ops::Range;

use crate::geo::{LatLon, polyline_length_m};

pub type NodeId = u32;
pub type SegmentId = u32;
/// `segment << 1 | direction`, see [`HalfEdge`].
pub type HalfEdgeId = u32;
/// Index into a profile's table of tag sets (the routing-relevant OSM tags of a way).
pub type TagSetId = u32;

/// Direction of travel along a segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    /// From `segment.a` to `segment.b` (the OSM way's direction).
    Forward,
    /// From `segment.b` to `segment.a`.
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HalfEdge {
    pub segment: SegmentId,
    pub dir: Dir,
}

impl HalfEdge {
    fn id(self) -> HalfEdgeId {
        self.segment << 1 | u32::from(self.dir == Dir::Backward)
    }

    fn from_id(id: HalfEdgeId) -> Self {
        let dir = if id & 1 == 0 {
            Dir::Forward
        } else {
            Dir::Backward
        };
        Self {
            segment: id >> 1,
            dir,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub a: NodeId,
    pub b: NodeId,
    pub tag_set: TagSetId,
    /// Length along the full geometry, in metres.
    pub length_m: f64,
    /// Intermediate points (excluding `a` and `b`) in `geometry`, in a→b order.
    via: Range<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    UnknownNode(NodeId),
    TooLarge,
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphError::UnknownNode(n) => write!(f, "unknown node id {n}"),
            GraphError::TooLarge => write!(f, "graph exceeds 32-bit id space"),
        }
    }
}

impl std::error::Error for GraphError {}

/// Collects nodes and segments, then freezes them into a [`Graph`].
#[derive(Debug, Default)]
pub struct GraphBuilder {
    nodes: Vec<LatLon>,
    segments: Vec<Segment>,
    geometry: Vec<LatLon>,
}

impl GraphBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, at: LatLon) -> Result<NodeId, GraphError> {
        let id = u32::try_from(self.nodes.len()).map_err(|_| GraphError::TooLarge)?;
        self.nodes.push(at);
        Ok(id)
    }

    /// Adds a segment `a → via… → b`. Both directions become half-edges.
    pub fn add_segment(
        &mut self,
        a: NodeId,
        b: NodeId,
        via: &[LatLon],
        tag_set: TagSetId,
    ) -> Result<SegmentId, GraphError> {
        let pa = *self
            .nodes
            .get(a as usize)
            .ok_or(GraphError::UnknownNode(a))?;
        let pb = *self
            .nodes
            .get(b as usize)
            .ok_or(GraphError::UnknownNode(b))?;
        // Half-edge ids need one spare bit.
        let id = u32::try_from(self.segments.len())
            .ok()
            .filter(|id| *id < (1 << 31))
            .ok_or(GraphError::TooLarge)?;
        let start = u32::try_from(self.geometry.len()).map_err(|_| GraphError::TooLarge)?;
        let end =
            u32::try_from(self.geometry.len() + via.len()).map_err(|_| GraphError::TooLarge)?;

        let mut line = Vec::with_capacity(via.len() + 2);
        line.push(pa);
        line.extend_from_slice(via);
        line.push(pb);

        self.geometry.extend_from_slice(via);
        self.segments.push(Segment {
            a,
            b,
            tag_set,
            length_m: polyline_length_m(&line),
            via: start..end,
        });
        Ok(id)
    }

    pub fn build(self) -> Graph {
        // Counting sort of half-edges by source node; order within a node is by
        // half-edge id, so the layout is deterministic.
        let n = self.nodes.len();
        let mut start = vec![0u32; n + 1];
        for s in &self.segments {
            start[s.a as usize + 1] += 1;
            start[s.b as usize + 1] += 1;
        }
        for i in 0..n {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        let mut adjacency = vec![0; self.segments.len() * 2];
        for (id, s) in (0u32..).zip(&self.segments) {
            for (from, dir) in [(s.a, Dir::Forward), (s.b, Dir::Backward)] {
                let slot = &mut fill[from as usize];
                adjacency[*slot as usize] = HalfEdge { segment: id, dir }.id();
                *slot += 1;
            }
        }
        Graph {
            nodes: self.nodes,
            segments: self.segments,
            geometry: self.geometry,
            adjacency_start: start,
            adjacency,
        }
    }
}

/// Immutable routing graph.
#[derive(Debug, Clone)]
pub struct Graph {
    nodes: Vec<LatLon>,
    segments: Vec<Segment>,
    geometry: Vec<LatLon>,
    adjacency_start: Vec<u32>,
    adjacency: Vec<HalfEdgeId>,
}

impl Graph {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn node(&self, id: NodeId) -> Option<LatLon> {
        self.nodes.get(id as usize).copied()
    }

    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    pub fn segment(&self, id: SegmentId) -> Option<&Segment> {
        self.segments.get(id as usize)
    }

    /// Half-edges leaving `node` (empty for unknown ids).
    pub fn outgoing(&self, node: NodeId) -> impl Iterator<Item = HalfEdge> + '_ {
        let i = node as usize;
        let range = match (self.adjacency_start.get(i), self.adjacency_start.get(i + 1)) {
            (Some(&s), Some(&e)) => s as usize..e as usize,
            _ => 0..0,
        };
        self.adjacency[range]
            .iter()
            .map(|&id| HalfEdge::from_id(id))
    }

    /// Node reached by travelling along `edge`.
    pub fn target(&self, edge: HalfEdge) -> Option<NodeId> {
        let s = self.segment(edge.segment)?;
        Some(match edge.dir {
            Dir::Forward => s.b,
            Dir::Backward => s.a,
        })
    }

    /// Full a→b geometry of a segment, endpoints included.
    pub fn segment_points(&self, id: SegmentId) -> Vec<LatLon> {
        let Some(s) = self.segment(id) else {
            return Vec::new();
        };
        let (Some(a), Some(b)) = (self.node(s.a), self.node(s.b)) else {
            return Vec::new();
        };
        let via = self
            .geometry
            .get(s.via.start as usize..s.via.end as usize)
            .unwrap_or(&[]);
        let mut pts = Vec::with_capacity(via.len() + 2);
        pts.push(a);
        pts.extend_from_slice(via);
        pts.push(b);
        pts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(lat: f64, lon: f64) -> LatLon {
        LatLon::new(lat, lon).unwrap()
    }

    #[test]
    fn csr_lists_both_directions() {
        let mut g = GraphBuilder::new();
        let a = g.add_node(p(0.0, 0.0)).unwrap();
        let b = g.add_node(p(0.0, 0.001)).unwrap();
        let c = g.add_node(p(0.001, 0.0)).unwrap();
        let ab = g.add_segment(a, b, &[p(0.0005, 0.0005)], 7).unwrap();
        let ac = g.add_segment(a, c, &[], 0).unwrap();
        let g = g.build();

        let from_a: Vec<_> = g.outgoing(a).collect();
        assert_eq!(
            from_a,
            vec![
                HalfEdge {
                    segment: ab,
                    dir: Dir::Forward
                },
                HalfEdge {
                    segment: ac,
                    dir: Dir::Forward
                },
            ]
        );
        let from_b: Vec<_> = g.outgoing(b).collect();
        assert_eq!(
            from_b,
            vec![HalfEdge {
                segment: ab,
                dir: Dir::Backward
            }]
        );
        assert_eq!(g.target(from_b[0]), Some(a));
        assert_eq!(g.outgoing(99).count(), 0);

        assert_eq!(
            g.segment_points(ab),
            vec![p(0.0, 0.0), p(0.0005, 0.0005), p(0.0, 0.001)]
        );
        let seg = g.segment(ab).unwrap();
        assert_eq!(seg.tag_set, 7);
        assert!(seg.length_m > crate::geo::haversine_m(p(0.0, 0.0), p(0.0, 0.001)));
    }

    #[test]
    fn rejects_unknown_nodes() {
        let mut g = GraphBuilder::new();
        let a = g.add_node(p(0.0, 0.0)).unwrap();
        assert_eq!(g.add_segment(a, 5, &[], 0), Err(GraphError::UnknownNode(5)));
    }
}

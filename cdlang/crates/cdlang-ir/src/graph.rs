use crate::anchor::{Anchor, AnchorId};

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Constraint {
    pub from: AnchorId,
    pub to: AnchorId,
    pub weight: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EdgeId(pub usize);

#[derive(Debug, Default)]
pub struct TemporalGraph {
    pub anchors: Vec<Anchor>,
    pub constraints: Vec<Constraint>,

    pub outgoing: Vec<Vec<EdgeId>>,
    pub incoming: Vec<Vec<EdgeId>>,

    pub symbols: HashMap<String, AnchorId>,
}

impl TemporalGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_anchor(&mut self, name: impl Into<String>) -> AnchorId {
        let id = AnchorId(self.anchors.len());

        self.anchors.push(Anchor { name: name.into(), region: None });
        id
    }

    pub fn add_constraint(
        &mut self,
        from: AnchorId,
        to: AnchorId,
        weight: i64,
    ) -> EdgeId {
        let id = EdgeId(self.constraints.len());

        self.constraints.push(Constraint { from, to, weight });
        self.outgoing[from.0].push(id);
        self.incoming[to.0].push(id);

        id
    }

    pub fn add_min_delay(
        &mut self,
        from: AnchorId,
        to: AnchorId,
        delay: i64,
    ) -> EdgeId {
        self.add_constraint(from, to, delay)
    }

    pub fn add_max_delay(
        &mut self,
        from: AnchorId,
        to: AnchorId,
        delay: i64,
    ) -> EdgeId {
        self.add_constraint(to, from, delay.checked_neg().unwrap())
    }

    pub fn add_exact_delay(
        &mut self,
        from: AnchorId,
        to: AnchorId,
        delay: i64
    ) -> (EdgeId, EdgeId) {
        let lower = self.add_min_delay(from, to, delay);
        let upper = self.add_max_delay(from, to, delay);
        (lower, upper)
    }
}
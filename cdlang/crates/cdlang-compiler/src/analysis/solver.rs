use cdlang_ir::graph::TemporalGraph;
use std::collections::BinaryHeap;

#[derive(Debug)]
pub struct Solution {
    pub timestamps: Vec<i64>,
}

#[derive(Debug)]
pub enum SolverError {
    PositiveCycle,
    Overflow,
}

pub fn solve(graph: &TemporalGraph) -> Result<Solution, SolverError> {
    let n = graph.anchors.len();
    let mut dist = vec![0i64;n];
    for _ in 0..n {
        let mut update = false;
        for edge in &graph.constraints {
            let (u, v) = (edge.from.0, edge.to.0);
            let cand = dist[u].checked_add(edge.weight).ok_or(SolverError::Overflow)?;
            if dist[v] < cand {
                dist[v] = cand;
                update = true;
            }
        }
        if !update {
            return Ok(Solution { timestamps: dist });
        }
    }
    if n == 0 {
        return Ok(Solution { timestamps: dist });
    }
    Err(SolverError::PositiveCycle)
}
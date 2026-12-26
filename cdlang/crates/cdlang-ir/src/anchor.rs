use crate::region::RegionId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnchorId(pub usize);

#[derive(Debug, Clone)]
pub struct Anchor {
    pub name: String,
    pub region: Option<RegionId>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnchorId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TemplateId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Rising,
    Falling,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemporalInst {
    Start {
        template: TemplateId,
    },

    Retard {
        anchor: AnchorId,
        release: u32,
    },

    Observe {
        anchor: AnchorId,
        pin: u8,
        edge: Edge,
    },

    Fence {
        anchor: AnchorId
    },

    Next {
        template: TemplateId,
    },

    Abort {
        reason: u16,
    },
}
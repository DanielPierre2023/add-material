use super::WireRef;
use add_material_engine::core::NodeId;
use egui::{Pos2, Vec2};

#[derive(Clone, Debug)]
pub(super) enum GraphDrag {
    Nodes {
        delta: Vec2,
    },
    Box {
        start: Pos2,
    },
    Wire {
        from: (NodeId, String),
        detached: Option<(NodeId, String)>,
    },
    /// Pulled from an unconnected input: it connects where it is dropped on an output
    InputWire {
        to: (NodeId, String),
    },
    /// Pressed on a wire: a click selects it, a drag pulls a reroute dot out of it
    WirePress {
        wire: WireRef,
        start: Pos2,
    },
    Pan(egui::PointerButton),
    Frame {
        id: u64,
        delta: Vec2,
        resize: bool,
        contents: add_material_engine::FrameContents,
    },
    Pin {
        id: u64,
        delta: Vec2,
    },
    Comment {
        id: u64,
        delta: Vec2,
    },
}

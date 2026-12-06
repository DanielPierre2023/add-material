use super::function_port::FunctionPort;
use crate::graph::{GraphCamera, canvas_geometry::CanvasGeometry, frame_hit::FrameHit};
use add_material_engine::core::Value;
use egui::{Rect, Response};

pub(super) struct FunctionCanvas {
    pub response: Response,
    pub camera: GraphCamera,
    pub geometry: CanvasGeometry,
    pub ports: Vec<FunctionPort>,
    pub nodes: Vec<(u32, Response)>,
    pub values: Vec<(u32, Value)>,
    pub frames: Vec<FrameHit>,
    pub comments: Vec<(u64, Rect)>,
    pub pins: Vec<(u64, Rect)>,
    pub clear_annotation: bool,
}

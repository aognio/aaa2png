use crate::style::StyleSet;

pub type NodeId = usize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagram {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: NodeId,
    /// Optional `{#id}` annotation; stripped from `text` and never rendered.
    pub label: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: NodeId,
    pub to: NodeId,
    pub direction: Direction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Down,
}

/// A parsed AAA document: the diagram plus any supplementary resources
/// (currently a style set, carried in a MIME envelope).
#[derive(Debug, Clone)]
pub struct Document {
    pub diagram: Diagram,
    pub styles: StyleSet,
}

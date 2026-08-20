pub mod layout;
pub mod model;
pub mod parser;
pub mod render;
pub mod svg;

pub use layout::{Options, PlacedEdge, PlacedNode, Scene, layout};
pub use model::{Diagram, Direction, Edge, Node, NodeId};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("parse error: {0}")]
    Parse(String),
    #[error("layout error: {0}")]
    Layout(String),
    #[error("render error: {0}")]
    Render(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub fn parse(source: &str) -> Result<Diagram, Error> {
    parser::parse(source).map_err(Error::Parse)
}

pub fn render_svg(diagram: &Diagram, options: &Options) -> Result<String, Error> {
    let scene = layout::layout(diagram, options).map_err(Error::Layout)?;
    Ok(svg::serialize(&scene, options))
}

pub fn render_png(diagram: &Diagram, options: &Options) -> Result<Vec<u8>, Error> {
    let scene = layout::layout(diagram, options).map_err(Error::Layout)?;
    let svg = svg::serialize(&scene, options);
    render::png_from_svg(&svg, options).map_err(Error::Render)
}

pub fn render_svg_from_source(source: &str, options: &Options) -> Result<String, Error> {
    let diagram = parse(source)?;
    render_svg(&diagram, options)
}

pub fn render_png_from_source(source: &str, options: &Options) -> Result<Vec<u8>, Error> {
    let diagram = parse(source)?;
    render_png(&diagram, options)
}

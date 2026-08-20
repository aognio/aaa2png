pub mod color;
pub mod layout;
pub mod mime;
pub mod model;
pub mod parser;
pub mod render;
pub mod style;
pub mod svg;

pub use color::{Color, GradientStop, LinearGradient, Paint, RadialGradient};
pub use layout::{Options, PlacedEdge, PlacedNode, Scene, layout};
pub use model::{Diagram, Direction, Document, Edge, Node, NodeId};
pub use style::{ResolvedStyle, StyleRule, StyleSet, Theme, parse_styles, resolve};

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

/// Parse a plain AAA source or a MIME-contained AAA document into a `Document`.
pub fn parse_document(source: &str) -> Result<Document, Error> {
    if mime::looks_like_mime(source) {
        let envelope = mime::parse_envelope(source).map_err(Error::Parse)?;
        let diagram = parser::parse(&envelope.aaa).map_err(Error::Parse)?;
        let styles = match &envelope.style {
            Some(s) => style::parse_styles(s).map_err(Error::Parse)?,
            None => StyleSet::default(),
        };
        Ok(Document { diagram, styles })
    } else {
        let diagram = parser::parse(source).map_err(Error::Parse)?;
        Ok(Document {
            diagram,
            styles: StyleSet::default(),
        })
    }
}

fn scene_and_styles(
    doc: &Document,
    options: &Options,
) -> Result<(Scene, Vec<ResolvedStyle>), Error> {
    let scene = layout::layout(&doc.diagram, options).map_err(Error::Layout)?;
    let resolved = style::resolve(&doc.diagram, &doc.styles, &Theme::default());
    Ok((scene, resolved))
}

pub fn render_svg(doc: &Document, options: &Options) -> Result<String, Error> {
    let (scene, resolved) = scene_and_styles(doc, options)?;
    Ok(svg::serialize(&scene, &resolved, options))
}

pub fn render_png(doc: &Document, options: &Options) -> Result<Vec<u8>, Error> {
    let (scene, resolved) = scene_and_styles(doc, options)?;
    let svg = svg::serialize(&scene, &resolved, options);
    render::png_from_svg(&svg, options).map_err(Error::Render)
}

pub fn render_svg_from_source(source: &str, options: &Options) -> Result<String, Error> {
    let doc = parse_document(source)?;
    render_svg(&doc, options)
}

pub fn render_png_from_source(source: &str, options: &Options) -> Result<Vec<u8>, Error> {
    let doc = parse_document(source)?;
    render_png(&doc, options)
}

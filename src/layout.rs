use crate::model::{Diagram, NodeId};

pub struct Options {
    pub font_family: String,
    pub font_size: f32,
    pub scale: f32,
    pub padding: f32,
    pub node_h_padding: f32,
    pub node_v_padding: f32,
    pub node_gap: f32,
    pub corner_radius: f32,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            font_family: "Helvetica".to_string(),
            font_size: 16.0,
            scale: 1.0,
            padding: 24.0,
            node_h_padding: 16.0,
            node_v_padding: 12.0,
            node_gap: 34.0,
            corner_radius: 8.0,
        }
    }
}

pub struct PlacedNode {
    pub id: NodeId,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub baseline: f32,
}

pub struct PlacedEdge {
    pub from: NodeId,
    pub to: NodeId,
    pub x: f32,
    pub y1: f32,
    pub y2: f32,
}

pub struct Scene {
    pub nodes: Vec<PlacedNode>,
    pub edges: Vec<PlacedEdge>,
    pub width: f32,
    pub height: f32,
}

struct Metrics {
    width: f32,
    ascent: f32,
    descent: f32,
}

fn load_face(db: &fontdb::Database, family: &str) -> Option<(Vec<u8>, u32)> {
    let query = fontdb::Query {
        families: &[fontdb::Family::Name(family)],
        weight: fontdb::Weight::NORMAL,
        stretch: fontdb::Stretch::Normal,
        style: fontdb::Style::Normal,
    };
    let id = db
        .query(&query)
        .or_else(|| db.faces().next().map(|f| f.id))?;
    let (source, index) = db.face_source(id)?;
    let bytes = match source {
        fontdb::Source::Binary(data) => (*data).as_ref().to_vec(),
        fontdb::Source::File(path) => std::fs::read(&path).ok()?,
        fontdb::Source::SharedFile(_, data) => (*data).as_ref().to_vec(),
    };
    Some((bytes, index))
}

fn measure(db: &fontdb::Database, text: &str, family: &str, size: f32) -> Option<Metrics> {
    let (data, index) = load_face(db, family)?;
    let face = ttf_parser::Face::parse(&data, index).ok()?;
    let upem = face.units_per_em() as f32;
    let scale = size / upem;

    let mut width = 0.0f32;
    for ch in text.chars() {
        if let Some(glyph) = face.glyph_index(ch)
            && let Some(adv) = face.glyph_hor_advance(glyph)
        {
            width += adv as f32 * scale;
        }
    }

    Some(Metrics {
        width,
        ascent: face.ascender() as f32 * scale,
        descent: (-face.descender() as f32) * scale,
    })
}

pub fn layout(diagram: &Diagram, options: &Options) -> Result<Scene, String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();

    let mut metrics = Vec::with_capacity(diagram.nodes.len());
    let mut max_width = 0.0f32;
    for node in &diagram.nodes {
        let m = measure(&db, &node.text, &options.font_family, options.font_size)
            .ok_or("unable to measure text: no usable font found")?;
        max_width = max_width.max(m.width);
        metrics.push(m);
    }

    let mut placed: Vec<PlacedNode> = Vec::with_capacity(diagram.nodes.len());
    let mut y = options.padding;
    for (node, m) in diagram.nodes.iter().zip(metrics.iter()) {
        let width = m.width + 2.0 * options.node_h_padding;
        let height = m.ascent + m.descent + 2.0 * options.node_v_padding;
        let x = options.padding + (max_width - width) / 2.0;
        let baseline = y + options.node_v_padding + m.ascent;
        placed.push(PlacedNode {
            id: node.id,
            text: node.text.clone(),
            x,
            y,
            width,
            height,
            baseline,
        });
        y += height + options.node_gap;
    }
    y -= options.node_gap;

    let width = max_width + 2.0 * options.padding;
    let height = y + options.padding;

    let mut edges = Vec::with_capacity(diagram.edges.len());
    for edge in &diagram.edges {
        let from = &placed[edge.from];
        let to = &placed[edge.to];
        edges.push(PlacedEdge {
            from: edge.from,
            to: edge.to,
            x: from.x + from.width / 2.0,
            y1: from.y + from.height,
            y2: to.y,
        });
    }

    Ok(Scene {
        nodes: placed,
        edges,
        width,
        height,
    })
}

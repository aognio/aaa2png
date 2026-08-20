use crate::color::{Color, Paint};
use crate::layout::{Options, Scene};
use crate::style::ResolvedStyle;

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn serialize(scene: &Scene, resolved: &[ResolvedStyle], options: &Options) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n",
        w = fmt(scene.width),
        h = fmt(scene.height),
    ));
    out.push_str("<defs>\n");
    out.push_str(
        "<marker id=\"arrow\" viewBox=\"0 0 12 12\" refX=\"12\" refY=\"6\" \
         markerWidth=\"8\" markerHeight=\"8\" orient=\"auto\">\n\
         <path d=\"M0 0 L12 6 L0 12 z\"/>\n\
         </marker>\n",
    );

    for (i, node) in scene.nodes.iter().enumerate() {
        let style = &resolved[i];
        if let Paint::LinearGradient(g) = &style.fill {
            emit_linear(&mut out, node, g, grad_id(i, "fill"));
        }
        if let Paint::RadialGradient(g) = &style.fill {
            emit_radial(&mut out, node, g, grad_id(i, "fill"));
        }
        if let Paint::LinearGradient(g) = &style.stroke {
            emit_linear(&mut out, node, g, grad_id(i, "stroke"));
        }
        if let Paint::RadialGradient(g) = &style.stroke {
            emit_radial(&mut out, node, g, grad_id(i, "stroke"));
        }
    }
    out.push_str("</defs>\n");

    for (i, node) in scene.nodes.iter().enumerate() {
        let style = &resolved[i];
        out.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"{r}\" \
             fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1.5\"/>\n",
            x = fmt(node.x),
            y = fmt(node.y),
            w = fmt(node.width),
            h = fmt(node.height),
            r = fmt(options.corner_radius),
            fill = paint_attr(&style.fill, grad_id(i, "fill")),
            stroke = paint_attr(&style.stroke, grad_id(i, "stroke")),
        ));
        out.push_str(&format!(
            "<text x=\"{cx}\" y=\"{by}\" font-family=\"{fam}\" font-size=\"{fs}\" \
             text-anchor=\"middle\" fill=\"{txt}\">{label}</text>\n",
            cx = fmt(node.x + node.width / 2.0),
            by = fmt(node.baseline),
            fam = options.font_family,
            fs = fmt(options.font_size),
            txt = style.text.solid_css(),
            label = escape(&node.text),
        ));
    }

    let edge_color = scene_edge_color(scene, resolved);
    for edge in &scene.edges {
        out.push_str(&format!(
            "<line x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" \
             stroke=\"{stroke}\" stroke-width=\"2\" marker-end=\"url(#arrow)\"/>\n",
            x = fmt(edge.x),
            y1 = fmt(edge.y1),
            y2 = fmt(edge.y2),
            stroke = edge_color,
        ));
    }

    out.push_str("</svg>\n");
    out
}

/// Edge color: default theme edge color unless a node's stroke overrides it.
fn scene_edge_color(scene: &Scene, resolved: &[ResolvedStyle]) -> String {
    if scene.edges.is_empty() {
        return Color::TRANSPARENT.to_css();
    }
    resolved[scene.edges[0].from].stroke.solid_css()
}

fn grad_id(node: usize, prop: &str) -> String {
    format!("grad-{node}-{prop}")
}

fn emit_linear(
    out: &mut String,
    node: &crate::layout::PlacedNode,
    g: &crate::color::LinearGradient,
    id: String,
) {
    let (x1, y1, x2, y2) = linear_geometry(g.angle_degrees, node);
    out.push_str(&format!(
        "<linearGradient id=\"{id}\" x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" gradientUnits=\"userSpaceOnUse\">\n",
        id = id, x1 = fmt(x1), y1 = fmt(y1), x2 = fmt(x2), y2 = fmt(y2),
    ));
    for stop in &g.stops {
        out.push_str(&format!(
            "<stop offset=\"{o}\" stop-color=\"{c}\"/>\n",
            o = fmt(stop.position * 100.0),
            c = stop.color.to_css(),
        ));
    }
    out.push_str("</linearGradient>\n");
}

fn emit_radial(
    out: &mut String,
    node: &crate::layout::PlacedNode,
    g: &crate::color::RadialGradient,
    id: String,
) {
    let cx = node.x + node.width / 2.0;
    let cy = node.y + node.height / 2.0;
    let r = (node.width / 2.0).hypot(node.height / 2.0);
    out.push_str(&format!(
        "<radialGradient id=\"{id}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" gradientUnits=\"userSpaceOnUse\">\n",
        id = id, cx = fmt(cx), cy = fmt(cy), r = fmt(r),
    ));
    for stop in &g.stops {
        out.push_str(&format!(
            "<stop offset=\"{o}\" stop-color=\"{c}\"/>\n",
            o = fmt(stop.position * 100.0),
            c = stop.color.to_css(),
        ));
    }
    out.push_str("</radialGradient>\n");
}

/// Endpoints of a CSS-convention linear gradient (0deg = to top, 90deg = right)
/// spanning the node's bounding box.
fn linear_geometry(angle_degrees: f32, node: &crate::layout::PlacedNode) -> (f32, f32, f32, f32) {
    let theta = angle_degrees.to_radians();
    let dx = theta.sin();
    let dy = -theta.cos();
    let cx = node.x + node.width / 2.0;
    let cy = node.y + node.height / 2.0;
    let extent = (dx.abs() * node.width + dy.abs() * node.height) / 2.0;
    (
        cx - dx * extent,
        cy - dy * extent,
        cx + dx * extent,
        cy + dy * extent,
    )
}

fn paint_attr(paint: &Paint, grad_ref: String) -> String {
    match paint {
        Paint::Solid(_) => paint.solid_css(),
        _ => format!("url(#{grad_ref})"),
    }
}

fn fmt(value: f32) -> String {
    let v = (value * 100.0).round() / 100.0;
    if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v}")
    }
}

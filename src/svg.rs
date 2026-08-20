use crate::layout::{Options, Scene};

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

pub fn serialize(scene: &Scene, options: &Options) -> String {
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
         <path d=\"M0 0 L12 6 L0 12 z\" fill=\"#64748b\"/>\n\
         </marker>\n",
    );
    out.push_str("</defs>\n");

    for node in &scene.nodes {
        out.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"{r}\" \
             fill=\"#ffffff\" stroke=\"#94a3b8\" stroke-width=\"1.5\"/>\n",
            x = fmt(node.x),
            y = fmt(node.y),
            w = fmt(node.width),
            h = fmt(node.height),
            r = fmt(options.corner_radius),
        ));
        out.push_str(&format!(
            "<text x=\"{cx}\" y=\"{by}\" font-family=\"{fam}\" font-size=\"{fs}\" \
             text-anchor=\"middle\" fill=\"#1e293b\">{txt}</text>\n",
            cx = fmt(node.x + node.width / 2.0),
            by = fmt(node.baseline),
            fam = options.font_family,
            fs = fmt(options.font_size),
            txt = escape(&node.text),
        ));
    }

    for edge in &scene.edges {
        out.push_str(&format!(
            "<line x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" \
             stroke=\"#64748b\" stroke-width=\"2\" marker-end=\"url(#arrow)\"/>\n",
            x = fmt(edge.x),
            y1 = fmt(edge.y1),
            y2 = fmt(edge.y2),
        ));
    }

    out.push_str("</svg>\n");
    out
}

fn fmt(value: f32) -> String {
    let v = (value * 100.0).round() / 100.0;
    if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v}")
    }
}

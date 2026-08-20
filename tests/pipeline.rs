use std::io::Cursor;

use aaa2png::{Options, Paint};

#[test]
fn parses_pipeline_into_three_nodes_and_two_edges() {
    let diagram = aaa2png::parse("A\n↓\nB\n↓\nC").unwrap();
    assert_eq!(diagram.nodes.len(), 3);
    assert_eq!(diagram.edges.len(), 2);
    assert_eq!(diagram.nodes[0].text, "A");
    assert_eq!(diagram.nodes[1].text, "B");
    assert_eq!(diagram.nodes[2].text, "C");
    assert_eq!((diagram.edges[0].from, diagram.edges[0].to), (0, 1));
    assert_eq!((diagram.edges[1].from, diagram.edges[1].to), (1, 2));
}

#[test]
fn parses_ascii_bar_arrow_pipeline() {
    let diagram = aaa2png::parse("A\n|\nv\nB").unwrap();
    assert_eq!(diagram.nodes.len(), 2);
    assert_eq!(diagram.edges.len(), 1);
    assert_eq!((diagram.edges[0].from, diagram.edges[0].to), (0, 1));
}

#[test]
fn node_id_annotation_becomes_label_not_text() {
    let diagram = aaa2png::parse("Agent {#agent}\n↓\nParser").unwrap();
    assert_eq!(diagram.nodes[0].text, "Agent");
    assert_eq!(diagram.nodes[0].label.as_deref(), Some("agent"));
    assert_eq!(diagram.nodes[1].label, None);
}

#[test]
fn plain_aaa_falls_back_without_mime() {
    let doc = aaa2png::parse_document("A\n↓\nB").unwrap();
    assert_eq!(doc.diagram.nodes.len(), 2);
    assert!(doc.styles.rules.is_empty());
}

#[test]
fn mime_document_yields_aaa_and_style_parts() {
    let source = include_str!("../examples/colored-pipeline.aaa");
    let doc = aaa2png::parse_document(source).unwrap();
    assert_eq!(doc.diagram.nodes.len(), 8);
    assert_eq!(doc.diagram.edges.len(), 7);
    assert_eq!(doc.diagram.nodes[0].text, "Agent");
    assert_eq!(doc.diagram.nodes[0].label.as_deref(), Some("agent"));
    assert_eq!(doc.styles.rules.len(), 7);
}

#[test]
fn colors_parse_and_normalize() {
    assert_eq!(
        aaa2png::Color::css("rebeccapurple"),
        Some(aaa2png::Color {
            r: 0x66,
            g: 0x33,
            b: 0x99,
            a: 0xff
        })
    );
    assert_eq!(
        aaa2png::Color::css("rgb(255, 0, 0)"),
        Some(aaa2png::Color {
            r: 255,
            g: 0,
            b: 0,
            a: 255
        })
    );
    assert!(aaa2png::Color::css("hsv(120, 100%, 100%)").is_some());
    assert_eq!(aaa2png::Color::css("rgba(255, 0, 0, 0.5)").unwrap().a, 128);
    assert_eq!(aaa2png::Color::css("#ff000080").unwrap().a, 128);
}

#[test]
fn gradient_parses_to_paint() {
    let styles = aaa2png::parse_styles("@#a { fill: linear(90deg, red, blue); }").unwrap();
    let paint = styles.rules[0].style.fill.as_ref().unwrap();
    assert!(matches!(paint, Paint::LinearGradient(_)));
}

#[test]
fn explicit_annotation_overrides_default_theme() {
    let source = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa\n\nAgent {#agent}\n↓\nParser\n\n--b\nContent-Type: text/x-aaa-style\n\n@#agent { fill: rebeccapurple; }\n\n--b--";
    let doc = aaa2png::parse_document(source).unwrap();
    let resolved = aaa2png::resolve(&doc.diagram, &doc.styles, &aaa2png::Theme::default());
    assert_eq!(
        resolved[0].fill,
        Paint::Solid(aaa2png::Color {
            r: 0x66,
            g: 0x33,
            b: 0x99,
            a: 0xff
        })
    );
    assert_eq!(resolved[1].fill, aaa2png::Theme::default().node_fill);
}

#[test]
fn svg_contains_expected_labels() {
    let source = "Agent\n↓\nParser\n↓\nRenderer";
    let svg = aaa2png::render_svg_from_source(source, &Options::default()).unwrap();
    assert!(svg.contains("Agent"));
    assert!(svg.contains("Parser"));
    assert!(svg.contains("Renderer"));
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("</svg>"));
    assert!(svg.contains("<rect"));
    assert!(svg.contains("<text"));
    assert!(svg.contains("<line"));
}

#[test]
fn colored_svg_has_gradients_and_no_annotations() {
    let source = include_str!("../examples/colored-pipeline.aaa");
    let svg = aaa2png::render_svg_from_source(source, &Options::default()).unwrap();
    assert!(svg.contains("<linearGradient"));
    assert!(svg.contains("<radialGradient"));
    assert!(svg.contains("#663399"));
    assert!(!svg.contains("{#agent}"));
    assert!(!svg.contains("{#png}"));
}

#[test]
fn png_is_rgba_transparent_with_content() {
    let source = "Agent\n↓\nParser";
    let bytes = aaa2png::render_png_from_source(source, &Options::default()).unwrap();

    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
    );

    let mut decoder = png::Decoder::new(Cursor::new(&bytes[..]));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size().expect("no output size")];
    let info = reader.next_frame(&mut buf).unwrap();

    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    assert!(info.width > 0 && info.height > 0);

    let (w, h) = (info.width as usize, info.height as usize);
    let bytes = &buf[..w * h * 4];

    assert_eq!(bytes[3], 0, "top-left corner must have alpha 0");
    assert_eq!(
        bytes[(w - 1) * 4 + 3],
        0,
        "top-right corner must have alpha 0"
    );
    assert_eq!(
        bytes[(h - 1) * w * 4 + 3],
        0,
        "bottom-left corner must have alpha 0"
    );
    assert_eq!(
        bytes[((h - 1) * w + w - 1) * 4 + 3],
        0,
        "bottom-right corner must have alpha 0"
    );

    assert!(
        bytes.chunks_exact(4).any(|p| p[3] != 0),
        "diagram content must be non-transparent"
    );
}

#[test]
fn colored_png_stays_transparent_even_with_colors() {
    let source = include_str!("../examples/colored-pipeline.aaa");
    let bytes = aaa2png::render_png_from_source(source, &Options::default()).unwrap();

    let mut decoder = png::Decoder::new(Cursor::new(&bytes[..]));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0u8; reader.output_buffer_size().expect("no output size")];
    let info = reader.next_frame(&mut buf).unwrap();
    let (w, h) = (info.width as usize, info.height as usize);
    let bytes = &buf[..w * h * 4];

    assert_eq!(bytes[3], 0);
    assert_eq!(bytes[(w - 1) * 4 + 3], 0);
    assert_eq!(bytes[(h - 1) * w * 4 + 3], 0);
    assert_eq!(bytes[((h - 1) * w + w - 1) * 4 + 3], 0);
    assert!(bytes.chunks_exact(4).any(|p| p[3] != 0));
}

#[test]
fn dangling_connector_is_a_parse_error() {
    assert!(aaa2png::parse("A\n↓").is_err());
    assert!(aaa2png::parse("A\n|").is_err());
    assert!(aaa2png::parse_document("A\nv").is_err());
}

#[test]
fn empty_and_whitespace_only_sources_error() {
    assert!(aaa2png::parse("").is_err());
    assert!(aaa2png::parse("  \n \n").is_err());
}

#[test]
fn rendering_is_deterministic() {
    let source = include_str!("../examples/colored-pipeline.aaa");
    let a = aaa2png::render_svg_from_source(source, &Options::default()).unwrap();
    let b = aaa2png::render_svg_from_source(source, &Options::default()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn whitespace_variants_produce_identical_svg() {
    let compact = aaa2png::render_svg_from_source("Agent\n↓\nParser", &Options::default()).unwrap();
    let spacious =
        aaa2png::render_svg_from_source("   Agent\n     ↓\n   Parser", &Options::default())
            .unwrap();
    assert_eq!(compact, spacious);
}

#[test]
fn special_characters_are_xml_escaped() {
    let svg = aaa2png::render_svg_from_source("A & B <rust> \"quoted\"\n↓\nC", &Options::default())
        .unwrap();
    assert!(
        svg.contains("A &amp; B &lt;rust&gt; &quot;quoted&quot;"),
        "{svg}"
    );
}

#[test]
fn scale_only_changes_raster_size_not_svg() {
    let source = "Agent\n↓\nParser";
    let svg1 = aaa2png::render_svg_from_source(source, &Options::default()).unwrap();
    let options = Options {
        scale: 3.0,
        ..Options::default()
    };
    let svg3 = aaa2png::render_svg_from_source(source, &options).unwrap();
    assert_eq!(svg1, svg3, "scale must not leak into SVG");

    let png1 = aaa2png::render_png_from_source(source, &Options::default()).unwrap();
    let png3 = aaa2png::render_png_from_source(source, &options).unwrap();
    let w1 = png_width(&png1);
    let w3 = png_width(&png3);
    assert!(w3 > w1, "3x scale must produce a wider PNG");
}

#[test]
fn padding_grows_the_canvas() {
    let source = "Agent\n↓\nParser";
    let base = aaa2png::render_svg_from_source(source, &Options::default()).unwrap();
    let options = Options {
        padding: 80.0,
        ..Options::default()
    };
    let padded = aaa2png::render_svg_from_source(source, &options).unwrap();
    assert_ne!(base, padded);
    assert!(
        svg_height(&padded) > svg_height(&base),
        "larger padding must increase canvas height"
    );
}

#[test]
fn mime_with_invalid_styles_is_an_error() {
    let source = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa\n\nA\n↓\nB\n\n--b\nContent-Type: text/x-aaa-style\n\n@#a { fill: notacolor; }\n\n--b--";
    assert!(aaa2png::parse_document(source).is_err());
}

#[test]
fn resolved_stroke_and_text_override_theme() {
    let source = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa\n\nA {#a}\n↓\nB\n\n--b\nContent-Type: text/x-aaa-style\n\n@#a { stroke: navy; text: white; }\n\n--b--";
    let doc = aaa2png::parse_document(source).unwrap();
    let resolved = aaa2png::resolve(&doc.diagram, &doc.styles, &aaa2png::Theme::default());
    let theme = aaa2png::Theme::default();
    assert_ne!(resolved[0].stroke, theme.node_stroke);
    assert_ne!(resolved[0].text, theme.node_text);
    assert_eq!(
        resolved[0].stroke,
        aaa2png::Paint::Solid(aaa2png::Color {
            r: 0,
            g: 0,
            b: 0x80,
            a: 0xff,
        })
    );
    assert_eq!(
        resolved[1].stroke, theme.node_stroke,
        "unstyled node keeps theme"
    );
}

fn png_width(bytes: &[u8]) -> u32 {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let reader = decoder.read_info().unwrap();
    reader.info().width
}

fn svg_height(svg: &str) -> f32 {
    let marker = "height=\"";
    let start = svg.find(marker).unwrap() + marker.len();
    let end = svg[start..].find('"').unwrap() + start;
    svg[start..end].parse().unwrap()
}

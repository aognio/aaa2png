use std::io::Cursor;

use aaa2png::Options;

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

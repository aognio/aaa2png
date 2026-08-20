use resvg::usvg;

use crate::layout::Options;

pub fn png_from_svg(svg: &str, options: &Options) -> Result<Vec<u8>, String> {
    let mut usvg_options = usvg::Options {
        font_family: options.font_family.clone(),
        font_size: options.font_size,
        ..usvg::Options::default()
    };
    usvg_options.fontdb_mut().load_system_fonts();

    let tree = usvg::Tree::from_str(svg, &usvg_options).map_err(|e| e.to_string())?;

    let size = tree.size();
    let (w, h) = (size.width().ceil() as u32, size.height().ceil() as u32);
    let scale = options.scale.max(0.001);
    let (pw, ph) = (
        (w as f32 * scale).ceil() as u32,
        (h as f32 * scale).ceil() as u32,
    );

    let mut pixmap = tiny_skia::Pixmap::new(pw.max(1), ph.max(1)).ok_or("cannot create pixmap")?;

    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, pw.max(1), ph.max(1));
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(pixmap.data())
            .map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
    }
    Ok(out)
}

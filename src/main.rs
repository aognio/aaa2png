use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use aaa2png::{Error, Options};
use clap::Parser;

fn is_stdout(path: &Path) -> bool {
    path.to_str() == Some("-")
}

#[derive(clap::Parser)]
#[command(
    name = "aaa2png",
    version,
    author = "Antonio Ognio <aognio@gmail.com>",
    about = "Agentic ASCII Art to SVG and transparent PNG",
    long_about = "Converts the simple ASCII diagrams naturally produced by LLMs and humans \
                  into deterministic, presentation-ready SVG and transparent RGBA PNG graphics.",
    after_help = "License: MIT - Copyright (c) 2026 Antonio Ognio"
)]
struct RenderArgs {
    /// Input .aaa file, or "-" for stdin
    input: String,
    /// Output file; format is inferred from the extension (.svg or .png)
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Force output format (defaults to inference from --output, then svg)
    #[arg(long, value_enum)]
    format: Option<Format>,
    /// Raster scale factor for PNG output
    #[arg(long)]
    scale: Option<f32>,
    /// Outer padding in pixels
    #[arg(long)]
    padding: Option<f32>,
    /// Font size in pixels
    #[arg(long)]
    font_size: Option<f32>,
    /// Font family used for measurement and rendering
    #[arg(long)]
    font_family: Option<String>,
}

#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
enum Format {
    Svg,
    Png,
}

#[derive(clap::Parser)]
#[command(
    name = "aaa2png",
    version,
    author = "Antonio Ognio <aognio@gmail.com>",
    about = "Validate AAA source without rendering",
    after_help = "License: MIT - Copyright (c) 2026 Antonio Ognio"
)]
struct CheckArgs {
    /// Input .aaa file, or "-" for stdin
    input: String,
}

fn read_input(input: &str) -> Result<String, Error> {
    if input == "-" {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        Ok(buf)
    } else {
        Ok(std::fs::read_to_string(input)?)
    }
}

fn render(args: RenderArgs) -> Result<(), Error> {
    let source = read_input(&args.input)?;

    let mut options = Options::default();
    if let Some(v) = args.font_family {
        options.font_family = v;
    }
    if let Some(v) = args.font_size {
        options.font_size = v;
    }
    if let Some(v) = args.padding {
        options.padding = v;
    }
    if let Some(v) = args.scale {
        options.scale = v;
    }

    let format = match (args.format, &args.output) {
        (Some(f), _) => f,
        (None, Some(path)) if !is_stdout(path) => match path.extension().and_then(|e| e.to_str()) {
            Some("png") => Format::Png,
            Some("svg") => Format::Svg,
            _ => Format::Svg,
        },
        (None, Some(_)) => Format::Svg,
        (None, None) => Format::Svg,
    };

    match format {
        Format::Svg => {
            let svg = aaa2png::render_svg_from_source(&source, &options)?;
            match &args.output {
                Some(path) if is_stdout(path) => print!("{svg}"),
                Some(path) => std::fs::write(path, svg)?,
                None => print!("{svg}"),
            }
        }
        Format::Png => {
            let png = aaa2png::render_png_from_source(&source, &options)?;
            match &args.output {
                Some(path) if is_stdout(path) => {
                    std::io::stdout().write_all(&png)?;
                }
                Some(path) => std::fs::write(path, png)?,
                None => {
                    return Err(Error::Io(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "PNG output requires --output (-o)",
                    )));
                }
            }
        }
    }
    Ok(())
}

fn check(args: CheckArgs) -> Result<(), Error> {
    let source = read_input(&args.input)?;
    let doc = aaa2png::parse_document(&source)?;
    println!(
        "OK: {} nodes, {} edges, {} style rules",
        doc.diagram.nodes.len(),
        doc.diagram.edges.len(),
        doc.styles.rules.len()
    );
    Ok(())
}

fn run() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().collect();
    let check_index = args
        .iter()
        .skip(1)
        .position(|a| !a.starts_with('-') && a == "check")
        .map(|p| p + 1);

    match check_index {
        Some(idx) => {
            let mut args = args;
            args.remove(idx);
            check(CheckArgs::parse_from(args))
        }
        None => render(RenderArgs::parse()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("aaa2png: {err}");
            ExitCode::FAILURE
        }
    }
}

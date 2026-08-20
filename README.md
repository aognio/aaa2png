# aaa2png

**Agentic ASCII Art to PNG**

<p align="center">
  <img src="https://github.com/aognio/aaa2png/blob/wip/assets/images/aaa2png-mascot-art.png" alt="aaa2png mascot" width="320">
</p>

Deterministic ASCII diagrams from LLMs to presentation-ready transparent PNG/SVG.

`aaa2png` converts the simple ASCII diagrams that LLMs and humans naturally produce into
polished, deterministic SVG and transparent RGBA PNG graphics — with no generative image
model involved. The source text is parsed into a semantic Diagram IR, laid out
deterministically, and rendered to real vector SVG that is then rasterized to true
RGBA transparency.

<p align="center">
  <img src="https://github.com/aognio/aaa2png/blob/wip/assets/images/examples/pipeline.png" alt="Pipeline example">
</p>

<p align="center">
  <img src="https://github.com/aognio/aaa2png/blob/wip/assets/images/examples/colored-pipeline.png" alt="Colored pipeline example">
</p>

## Features

| Capability | Description |
|---|---|
| Deterministic | Same source + options + font environment = same output. No randomness, no model calls, no network. |
| Semantic parsing | ASCII conventions become real diagram elements (nodes, edges, arrows), not terminal cell replicas. |
| Two output formats | Canonical SVG and transparent RGBA PNG derived from that same SVG. |
| Real transparency | Background pixels are exactly `RGBA(0,0,0,0)`; no white or checkerboard fakes. |
| Node IDs | `{#id}` annotations for targeted styling, never rendered as text. |
| Styles & gradients | CSS-inspired `@#id` annotations with solid colors, named colors, and `linear()` / `radial()` gradients. |
| MIME envelopes | Package AAA plus a style part in one RFC-compliant multipart document. |
| Library + CLI | Reusable Rust core with a thin command-line wrapper. |
| Measured typography | Label widths are measured from the actual font (fontdb + ttf-parser), not guessed. |

## Installation

### As a Rust dependency (library)

```toml
[dependencies]
aaa2png = "0.1.0"
```

This pulls in the library only — no CLI binary, no `clap` dependency.

If you also want the binary:

```toml
[dependencies]
aaa2png = { version = "0.1.0", features = ["cli"] }
```

### From source via cargo (binary)

```bash
cargo install --path .
```

Installs the `aaa2png` binary into your cargo bin directory.

### Production build + install to /usr/local/bin

```bash
make install                    # builds --release and copies to /usr/local/bin
```

Or with a custom prefix:

```bash
make install PREFIX="$HOME"     # copies to $HOME/bin
```

### Feature flags

| Feature | Default | Description |
|---|---|---|
| `cli` | yes | Enables the `aaa2png` binary (adds `clap` dependency). Disable with `default-features = false` for library-only use. |

## Usage

### CLI

```bash
# Render to PNG (transparent RGBA)
aaa2png diagram.aaa -o diagram.png

# Render to SVG
aaa2png diagram.aaa -o diagram.svg

# Read from stdin
cat diagram.aaa | aaa2png - -o diagram.png

# Validate without rendering
aaa2png check diagram.aaa

# Help and version
aaa2png --help
aaa2png --version
```

The output format is inferred from the `-o` extension (`.png` / `.svg`) and can be forced with
`--format png|svg`. Without `-o`, SVG is written to stdout. `-o -` writes to stdout.

### CLI options

| Option | Description |
|---|---|
| `-o, --output` | Output file; format inferred from extension |
| `--format` | Force `svg` or `png` |
| `--scale` | Raster scale factor for PNG output |
| `--padding` | Outer padding in pixels |
| `--font-size` | Font size in pixels |
| `--font-family` | Font family used for measurement and rendering |

### Library

```rust
use aaa2png::{Options, render_svg_from_source, render_png_from_source};

let source = "Agent\n↓\nParser\n↓\nRenderer";
let options = Options::default();

// Render to SVG string
let svg = render_svg_from_source(source, &options)?;

// Render to PNG bytes
let png = render_png_from_source(source, &options)?;
```

The library works without the `cli` feature — add `aaa2png` with `default-features = false` to
avoid pulling in `clap`.

#### Two-stage API

For more control, parse first and render later:

```rust
use aaa2png::{parse_document, render_svg, render_png, Options, Theme, resolve};

let doc = parse_document(source)?;
let options = Options::default();

// SVG
let svg = render_svg(&doc, &options)?;

// PNG
let png = render_png(&doc, &options)?;

// Or inspect the resolved styles before rendering
let resolved = resolve(&doc.diagram, &doc.styles, &Theme::default());
```

### Public API reference

#### Top-level functions

| Function | Signature | Description |
|---|---|---|
| `parse` | `fn parse(source: &str) -> Result<Diagram, Error>` | Parse plain AAA source into a `Diagram`. |
| `parse_document` | `fn parse_document(source: &str) -> Result<Document, Error>` | Parse plain AAA or a MIME envelope into a `Document` (diagram + styles). |
| `render_svg` | `fn render_svg(doc: &Document, options: &Options) -> Result<String, Error>` | Render a `Document` to SVG. |
| `render_png` | `fn render_png(doc: &Document, options: &Options) -> Result<Vec<u8>, Error>` | Render a `Document` to transparent RGBA PNG bytes. |
| `render_svg_from_source` | `fn render_svg_from_source(source: &str, options: &Options) -> Result<String, Error>` | Convenience: parse + render SVG in one call. |
| `render_png_from_source` | `fn render_png_from_source(source: &str, options: &Options) -> Result<Vec<u8>, Error>` | Convenience: parse + render PNG in one call. |

#### Core types

| Type | Description |
|---|---|
| `Diagram` | Parsed diagram: `nodes: Vec<Node>` + `edges: Vec<Edge>`. |
| `Node` | A node with `id: NodeId`, optional `label: Option<String>` (`{#id}`), and `text: String`. |
| `Edge` | An edge with `from: NodeId`, `to: NodeId`, and `direction: Direction`. |
| `Document` | A `Diagram` plus a `StyleSet` (from MIME envelope or empty). |
| `Options` | Layout and rendering options (font, padding, scale, corner radius). |
| `Error` | Error enum: `Parse`, `Layout`, `Render`, `Io`. |

#### Style types

| Type | Description |
|---|---|
| `StyleSet` | Collection of `StyleRule`s parsed from the style part. |
| `StyleRule` | A selector (`@#id`) and a `NodeStyle` (fill, stroke, text). |
| `Theme` | Default visual theme applied to all nodes (overridden by `StyleRule`s). |
| `ResolvedStyle` | Per-node resolved paint after applying theme + rules. |
| `resolve` | `fn resolve(diagram, styles, theme) -> Vec<ResolvedStyle>` |

#### Color and paint types

| Type | Description |
|---|---|
| `Color` | RGBA color (`r`, `g`, `b`, `a: u8`). Parse with `Color::css("rebeccapurple")`. |
| `Paint` | `Solid(Color)` / `LinearGradient(...)` / `RadialGradient(...)`. |
| `LinearGradient` | `angle_degrees: f32` + `stops: Vec<GradientStop>`. |
| `RadialGradient` | `stops: Vec<GradientStop>`. |
| `GradientStop` | `position: f32` (0.0–1.0) + `color: Color`. |

## AAA syntax

The first release intentionally supports a tiny subset of Agentic ASCII Art: **vertical pipelines**.

```text
Foo
 ↓
Bar
 ↓
Baz
```

The ASCII equivalent also works:

```text
Foo
 |
 v
Bar
```

Whitespace and horizontal indentation are forgiving — these all mean the same thing:

| Form | Example |
|---|---|
| Compact | `Agent` / `↓` / `Parser` |
| Indented | `  Agent` / `  ↓` / `  Parser` |
| Deeply indented | `   Agent` / `     ↓` / `   Parser` |

### Node IDs

Nodes may carry an optional `{#id}` annotation. It is metadata only and never rendered:

```text
Agent {#agent}
  ↓
Parser {#parser}
```

### Styles and colors

A document may be packaged as a MIME multipart entity carrying the AAA plus a style part
(`text/x-aaa-style`). The style part uses a tiny CSS-inspired annotation grammar that is
**not CSS** — no selectors, cascade, specificity, or inheritance. Only `fill`, `stroke`,
and `text` with ID targeting (`@#id`) are supported.

```text
Content-Type: multipart/mixed; boundary="aaa2png-boundary"

--aaa2png-boundary
Content-Type: text/x-aaa; charset=utf-8

Agent {#agent}
  ↓
Parser {#parser}

--aaa2png-boundary
Content-Type: text/x-aaa-style; charset=utf-8

@#agent {
    fill: rebeccapurple;
    text: white;
}

@#parser {
    fill: linear(135deg, #ffcc00, #ff6600);
    text: black;
}

--aaa2png-boundary--
```

| Feature | Syntax | Example |
|---|---|---|
| Named color | CSS name | `rebeccapurple`, `transparent` |
| Hex color | `#rgb` / `#rrggbb` / `#rrggbbaa` | `#663399`, `#ff000080` |
| RGB | `rgb(r, g, b)` / `rgba(r, g, b, a)` | `rgb(255, 0, 0)`, `rgba(255, 0, 0, 0.5)` |
| HSL | `hsl(h, s%, l%)` / `hsla(...)` | `hsl(120, 100%, 50%)` |
| HSV | `hsv(h, s%, v%)` / `hsva(...)` | `hsv(120, 100%, 100%)` |
| Linear gradient | `linear(angle, color, color, ...)` | `linear(135deg, #ffcc00, #ff6600)` |
| Radial gradient | `radial(color, color, ...)` | `radial(red, blue)` |

See `examples/colored-pipeline.aaa` for a complete example.

## Transparency

PNG output uses a genuine alpha channel. Pixels outside the diagram geometry are exactly
transparent (`R=G=B=A=0`). No white or checkerboard background is drawn, and SVG output
contains no background rectangle by default.

## Architecture

| Stage | Component | Description |
|---|---|---|
| 1 | Detection | Plain AAA or MIME envelope? |
| 2 | Parsing | AAA parser + style parser (separate, independent) |
| 3 | IR | `Diagram` + `StyleSet` → `Document` |
| 4 | Resolution | Theme defaults + `@#id` rules → per-node `ResolvedStyle` |
| 5 | Layout | Measured typography → `Scene` (placed nodes + edges) |
| 6 | SVG | Canonical `<rect>` / `<text>` / `<line>` with gradient `<defs>` |
| 7 | PNG | resvg → tiny-skia rasterization with true alpha |

Plain AAA never requires MIME parsing, and MIME is only an envelope — AAA (structure),
style annotations (appearance), and MIME (packaging) remain three separate concerns with
separate parsers.

## Development

| Command | Description |
|---|---|
| `make check` | `cargo test` + `cargo clippy` (warnings denied) |
| `make lint` | `cargo clippy` |
| `make fmt` | `cargo fmt` |
| `make release` | Optimized build |
| `make test` | Run all tests |
| `make build` | Debug build |
| `make clean` | Clean build artifacts |

## Status

See [CHANGELOG.md](https://github.com/aognio/aaa2png/blob/wip/CHANGELOG.md) for the release history.

Known limitations for v0.1:

- Only vertical pipelines are parsed; horizontal pipelines, branches, boxes, and edge labels are future work.
- Fonts are resolved from the host system (default `Helvetica`); deterministic typography across operating systems is a refinement area.
- Theme/palette files and `$name` palette references are designed for but not yet implemented.
- `--scale` affects PNG rasterization only.

## License

MIT License - Copyright (c) 2026 Antonio Ognio

Made with ❤️ from 🇵🇪. El Perú es clave 🔑.
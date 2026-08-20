# aaa2png

**Agentic ASCII Art to PNG**

<p align="center">
  <img src="https://github.com/aognio/aaa2png/blob/main/assets/images/aaa2png-mascot-art.png" alt="aaa2png mascot" width="320">
</p>

Deterministic ASCII diagrams from LLMs to presentation-ready transparent PNG/SVG.

`aaa2png` converts the simple ASCII diagrams that LLMs and humans naturally produce into
polished, deterministic SVG and transparent RGBA PNG graphics — with no generative image
model involved. The source text is parsed into a semantic Diagram IR, laid out
deterministically, and rendered to real vector SVG that is then rasterized to true
RGBA transparency.

<p align="center">
  <img src="https://github.com/aognio/aaa2png/blob/main/assets/images/examples/pipeline.png" alt="Pipeline example">
</p>

<p align="center">
  <img src="https://github.com/aognio/aaa2png/blob/main/assets/images/examples/colored-pipeline.png" alt="Colored pipeline example">
</p>

## Features

- **Deterministic** — same source + options + font environment → same output. No randomness, no model calls, no network.
- **Semantic** — ASCII conventions become real diagram elements (nodes, edges, arrows), not terminal cell replicas.
- **Two output formats** — canonical SVG and transparent RGBA PNG derived from that same SVG.
- **Real transparency** — background pixels are exactly `RGBA(0,0,0,0)`; no white or checkerboard fakes.
- **Node IDs** — `{#id}` annotations for targeted styling, never rendered as text.
- **Styles & gradients** — CSS-inspired `@#id` annotations with solid colors, named colors, and `linear()` / `radial()` gradients.
- **MIME envelopes** — package AAA plus a style part in one RFC-compliant multipart document.
- **Library + CLI** — reusable Rust core with a thin command-line wrapper.
- **Measured typography** — label widths are measured from the actual font (fontdb + ttf-parser), not guessed.

## Installation

### From source via cargo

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

Other targets: `make build`, `make release`, `make test`, `make lint`, `make check`, `make clean`, `make uninstall`.

## Usage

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
`--format png|svg`. Without `-o`, SVG is written to stdout.

### Options

| Option | Description |
|--------|-------------|
| `-o, --output` | Output file; format inferred from extension |
| `--format` | Force `svg` or `png` |
| `--scale` | Raster scale factor for PNG output |
| `--padding` | Outer padding in pixels |
| `--font-size` | Font size in pixels |
| `--font-family` | Font family used for measurement and rendering |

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

```text
Agent
↓
Parser
```

```text
Agent
  ↓
Parser
```

```text
   Agent
     ↓
   Parser
```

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

Supported color syntax (via `csscolorparser`): CSS named colors (`rebeccapurple`, `transparent`, ...),
`#rgb` / `#rrggbb` / `#rrggbbaa`, `rgb()` / `rgba()`, `hsl()` / `hsla()`, `hsv()` / `hsva()`.
Fills also accept two-stop gradients: `linear(135deg, #ffcc00, #ff6600)` and `radial(red, blue)`.

See `examples/colored-pipeline.aaa` for a complete example.

## Transparency

PNG output uses a genuine alpha channel. Pixels outside the diagram geometry are exactly
transparent (`R=G=B=A=0`). No white or checkerboard background is drawn, and SVG output
contains no background rectangle by default.

## Architecture

```
AAA / MIME
   ↓
Detection
   ↓
AAA parser + style parser
   ↓
Diagram IR + Styles
   ↓
Style resolution
   ↓
Layout
   ↓
Scene
   ↓
SVG (canonical)
   ↓
resvg → tiny-skia
   ↓
transparent RGBA PNG
```

Plain AAA never requires MIME parsing, and MIME is only an envelope — AAA (structure),
style annotations (appearance), and MIME (packaging) remain three separate concerns with
separate parsers.

The crate exposes a reusable library: `aaa2png::parse`, `aaa2png::parse_document`,
`aaa2png::render_svg`, `aaa2png::render_png`. The CLI is a thin wrapper.

## Development

```bash
make check       # cargo test + cargo clippy (warnings denied)
make lint        # cargo clippy
make fmt         # cargo fmt
make release     # optimized build
```

## Status

See [CHANGELOG.md](https://github.com/aognio/aaa2png/blob/main/CHANGELOG.md) for the release history.

Known limitations for v0.1:

- Only vertical pipelines are parsed; horizontal pipelines, branches, boxes, and edge labels are future work.
- Fonts are resolved from the host system (default `Helvetica`); deterministic typography across operating systems is a refinement area.
- Theme/palette files and `$name` palette references are designed for but not yet implemented.
- `--scale` affects PNG rasterization only.

## License

MIT License - Copyright (c) 2026 Antonio Ognio

Made with ❤️  from 🇵🇪. El Perú es clave 🔑.

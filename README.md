# aaa2png

**Agentic ASCII Art to PNG**

`aaa2png` converts the simple ASCII diagrams naturally produced by LLMs and humans into deterministic, presentation-ready SVG and transparent PNG graphics.

No image-generation model is involved. The source text is parsed into a semantic diagram IR, laid out deterministically, and rendered to real vector SVG that is then rasterized to true RGBA transparency.

## Pipeline

```text
Agent
  ↓
Agentic ASCII Art (AAA)
  ↓
aaa2png parser
  ↓
Diagram IR
  ↓
Layout
  ↓
SVG
  ↓
resvg + tiny-skia
  ↓
PNG (RGBA)
```

That exact file ships as `examples/pipeline.aaa`.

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

The output format is inferred from the `-o` extension (`.png` / `.svg`); it can be forced with `--format png|svg`. Without `-o`, SVG is written to stdout.

## Installation

### From source via cargo

```bash
cargo install --path .          # installs `aaa2png` into your cargo bin directory
```

### Production build + install to /usr/local/bin

```bash
make install                    # builds --release and copies to /usr/local/bin
```

Or with a custom prefix:

```bash
make install PREFIX="$HOME"     # copies to $HOME/bin
```

Other targets: `make build`, `make release`, `make test`, `make lint`, `make check`, `make clean`, `make uninstall`.

## Options

| Option | Description |
|--------|-------------|
| `-o, --output` | Output file; format inferred from extension |
| `--format` | Force `svg` or `png` |
| `--scale` | Raster scale factor for PNG output |
| `--padding` | Outer padding in pixels |
| `--font-size` | Font size in pixels |
| `--font-family` | Font family used for measurement and rendering |

## Supported AAA syntax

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

Whitespace and horizontal indentation are forgiving; the three forms above are equivalent:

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

### Styles

A document may be packaged as a MIME multipart entity carrying AAA plus a style part
(`text/x-aaa-style`). Styles use a tiny CSS-inspired annotation grammar that is **not CSS**
— no selectors, cascade, or inheritance. Only `fill`, `stroke`, and `text` with ID targeting
(`@#id`) are supported.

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

This ships as `examples/colored-pipeline.aaa`.

Supported color syntax (via `csscolorparser`): CSS named colors, `#rgb` / `#rrggbb` /
`#rrggbbaa`, `rgb()` / `rgba()`, `hsl()` / `hsla()`, `hsv()` / `hsva()`, and `transparent`.
Fills also accept two-stop gradients: `linear(135deg, #ffcc00, #ff6600)` and
`radial(red, blue)`.

## Transparency

PNG output uses a genuine alpha channel. Pixels outside the diagram geometry are exactly transparent (`R=G=B=A=0`). No white/checkerboard background is drawn, and SVG output contains no background rectangle by default.

## Architecture

```
AAA/MIME → Detection → AAA parser + style parser → Diagram IR + Styles
              → Style resolution → Layout → Scene → SVG → resvg → tiny-skia → RGBA PNG
```

The crate exposes a reusable library (`aaa2png::parse`, `aaa2png::parse_document`,
`aaa2png::render_svg`, `aaa2png::render_png`); the CLI is a thin wrapper. Plain AAA never
requires MIME parsing, and MIME is only an envelope — AAA and styles remain separate concerns.

## Status

Vertical pipelines, node IDs, solid/gradient styles via MIME envelopes, and transparent
rendering work. Fonts are resolved from the host system (default family `Helvetica`);
deterministic typography across operating systems is a known refinement area. Horizontal
pipelines, branches, boxes, edge labels, theme files, and `$palette` references are planned
for later iterations.

## License

MIT
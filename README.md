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

## Supported AAA syntax (v0.1)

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

## Transparency

PNG output uses a genuine alpha channel. Pixels outside the diagram geometry are exactly transparent (`R=G=B=A=0`). No white/checkerboard background is drawn, and SVG output contains no background rectangle by default.

## Architecture

```
AAA source → Parser → Diagram IR → Layout → Scene → SVG → resvg → tiny-skia → RGBA PNG
```

The crate exposes a reusable library (`aaa2png::parse`, `aaa2png::render_svg`, `aaa2png::render_png`); the CLI is a thin wrapper.

## Status

Initial release. Only vertical pipelines are supported. Fonts are resolved from the host system (default family `Helvetica`); deterministic typography across operating systems is a known refinement area. Horizontal pipelines, branches, boxes, and edge labels are planned for later iterations.

## License

MIT
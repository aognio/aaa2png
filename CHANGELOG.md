# Changelog

All notable changes to `aaa2png` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Official project logo (pending).

## [0.1.0] - 2026-08-20

### Added
- `aaa2png` crate and CLI: Agentic ASCII Art → SVG + transparent RGBA PNG.
- Parser for vertical pipelines:
  - Unicode `↓` connectors.
  - ASCII `|` + `v` connectors.
  - Forgiving whitespace and horizontal indentation.
  - Useful parse errors (orphan connector, duplicate arrowhead) — no panics.
- Optional node IDs via `{#id}` annotations, stripped from rendered text.
- Semantic Diagram IR (`Diagram`, `Node`, `Edge`, `Direction`).
- Deterministic vertical layout with measured text widths (fontdb + ttf-parser).
- Vector node geometry, arrows, and arrowheads; centered labels; antialiasing.
- SVG as the canonical rendered artifact:
  - Human-inspectable `<rect>` / `<text>` / `<line>` + arrowhead marker.
  - No background rectangle by default.
- Transparent RGBA PNG via resvg + tiny-skia:
  - Genuine alpha channel; background pixels are exactly `RGBA(0,0,0,0)`.
  - `--scale` raster scaling for PNG output.
- MIME multipart envelopes via `mail-parser`:
  - `text/x-aaa` and `text/x-aaa-style` parts.
  - Conservative detection so plain AAA never requires MIME parsing.
- Colors via `csscolorparser`:
  - CSS named colors (`rebeccapurple`, `transparent`, ...).
  - Hex (`#rgb`, `#rrggbb`, `#rrggbbaa`).
  - `rgb()` / `rgba()`, `hsl()` / `hsla()`, `hsv()` / `hsva()`.
- Paint model with solid fills plus two-stop `linear(angle, a, b)` and
  `radial(a, b)` gradients (rendered through SVG defs, not re-rasterized).
- Tiny CSS-inspired style annotations (`@#id { fill/stroke/text: ... }`) with
  explicit precedence over the built-in default theme.
- CLI:
  - `aaa2png <input> -o output.(png|svg)`; format inferred from extension.
  - stdin via `-` (both input and output `-o -`).
  - `aaa2png check <input>` validation subcommand.
  - `--format`, `--scale`, `--padding`, `--font-size`, `--font-family`.
  - `--help` and `--version` (0.1.0), with author and license metadata.
- Examples: `examples/pipeline.aaa` (plain) and `examples/colored-pipeline.aaa`
  (MIME + styles). Generated images in `assets/images/examples/`.
- Tests: parser, node IDs, colors, gradients, MIME envelope, style resolution,
  SVG labels, and PNG transparency invariants.
- Build tooling: Makefile (`build`, `release`, `install`, `uninstall`, `test`,
  `lint`, `fmt`, `check`, `clean`); `cargo install --path .` support.

### Fixed
- Connector classification treats words containing `v`/`V` (e.g. `SVG`,
  `resvg + tiny-skia`) as node text, not arrows.
- `-o -` writes output to stdout instead of creating a literal file named `-`.
- `fmt` normalizes negative zero to zero.
- MIME body extraction strips trailing newlines before boundary markers.
- Dangling connectors at EOF (e.g. `A\n↓`) now produce a parse error.

### Known limitations (v0.1)
- Only vertical pipelines are parsed; horizontal pipelines, branches, boxes,
  and edge labels are future work.
- Fonts are resolved from the host system (default `Helvetica`); deterministic
  typography across operating systems is a known refinement area.
- Theme/palette files and `$name` palette references are designed for but not
  yet implemented.
- `--scale` affects PNG rasterization only.

[0.1.0]: https://github.com/aognio/aaa2png/releases/tag/v0.1.0
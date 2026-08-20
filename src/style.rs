use crate::color::{Color, GradientStop, LinearGradient, Paint, RadialGradient};
use crate::model::{Diagram, Node};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeStyle {
    pub fill: Option<Paint>,
    pub stroke: Option<Paint>,
    pub text: Option<Paint>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StyleRule {
    /// ID selector (`@#name`) matching a node's `{#name}` label.
    pub selector: String,
    pub style: NodeStyle,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StyleSet {
    pub rules: Vec<StyleRule>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub node_fill: Paint,
    pub node_stroke: Paint,
    pub node_text: Paint,
    pub edge: Paint,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            node_fill: Paint::Solid(Color {
                r: 0xff,
                g: 0xff,
                b: 0xff,
                a: 0xff,
            }),
            node_stroke: Paint::Solid(Color {
                r: 0x94,
                g: 0xa3,
                b: 0xb8,
                a: 0xff,
            }),
            node_text: Paint::Solid(Color {
                r: 0x1e,
                g: 0x29,
                b: 0x3b,
                a: 0xff,
            }),
            edge: Paint::Solid(Color {
                r: 0x64,
                g: 0x74,
                b: 0x8b,
                a: 0xff,
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedStyle {
    pub fill: Paint,
    pub stroke: Paint,
    pub text: Paint,
}

pub fn parse_styles(source: &str) -> Result<StyleSet, String> {
    let lines: Vec<&str> = source.lines().map(str::trim).collect();
    let mut rules = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        if line.is_empty() {
            i += 1;
            continue;
        }
        let body = line
            .strip_prefix("@#")
            .ok_or_else(|| format!("expected a style rule starting with @#id {{, got: {line:?}"))?;
        let open = body
            .find('{')
            .ok_or_else(|| format!("style rule missing '{{': {line:?}"))?;
        let selector = body[..open].trim();
        if selector.is_empty() {
            return Err("style rule has an empty selector".to_string());
        }

        let mut body_text = body[open + 1..].to_string();
        i += 1;
        loop {
            if let Some(close) = body_text.find('}') {
                let chunk = &body_text[..close];
                let style = parse_rule_body(chunk)?;
                rules.push(StyleRule {
                    selector: selector.to_string(),
                    style,
                });
                break;
            }
            if i >= lines.len() {
                return Err(format!("unterminated style rule @#{selector}"));
            }
            body_text.push('\n');
            body_text.push_str(lines[i]);
            i += 1;
        }
    }

    Ok(StyleSet { rules })
}

fn parse_rule_body(body: &str) -> Result<NodeStyle, String> {
    let mut style = NodeStyle::default();
    for property in body.split(';') {
        let property = property.trim();
        if property.is_empty() {
            continue;
        }
        let (name, value) = property
            .split_once(':')
            .ok_or_else(|| format!("invalid style property line: {property:?}"))?;
        let value = value.trim();
        if value.is_empty() {
            return Err(format!("style property {name:?} has an empty value"));
        }
        let paint = parse_paint(value)?;
        match name.trim() {
            "fill" => style.fill = Some(paint),
            "stroke" => style.stroke = Some(paint),
            "text" => style.text = Some(paint),
            other => return Err(format!("unknown style property: {other:?}")),
        }
    }
    Ok(style)
}

fn parse_paint(value: &str) -> Result<Paint, String> {
    let value = value.trim();
    if let Some(inner) = parse_function(value, "linear") {
        return parse_linear(inner);
    }
    if let Some(inner) = parse_function(value, "radial") {
        return parse_radial(inner);
    }
    let color = Color::css(value).ok_or_else(|| format!("invalid color: {value:?}"))?;
    Ok(Paint::Solid(color))
}

fn parse_function<'a>(value: &'a str, name: &str) -> Option<&'a str> {
    let prefix = format!("{name}(");
    let rest = value.strip_prefix(&prefix)?.strip_suffix(')')?;
    Some(rest)
}

fn parse_stops(colors: &[&str]) -> Result<Vec<GradientStop>, String> {
    if colors.len() < 2 {
        return Err("gradients need at least two color stops".to_string());
    }
    let last = (colors.len() - 1) as f32;
    let mut stops = Vec::with_capacity(colors.len());
    for (i, c) in colors.iter().enumerate() {
        let color = Color::css(c.trim())
            .ok_or_else(|| format!("invalid gradient color: {:?}", c.trim()))?;
        stops.push(GradientStop {
            position: i as f32 / last,
            color,
        });
    }
    Ok(stops)
}

fn parse_linear(inner: &str) -> Result<Paint, String> {
    let (angle, rest) = inner
        .split_once(',')
        .ok_or_else(|| "linear() needs an angle and colors".to_string())?;
    let angle = angle
        .trim()
        .strip_suffix("deg")
        .ok_or_else(|| "linear() angle must be in degrees, e.g. 135deg".to_string())?
        .trim()
        .parse::<f32>()
        .map_err(|_| "invalid gradient angle".to_string())?;
    let colors: Vec<&str> = rest.split(',').map(str::trim).collect();
    Ok(Paint::LinearGradient(LinearGradient {
        angle_degrees: angle,
        stops: parse_stops(&colors)?,
    }))
}

fn parse_radial(inner: &str) -> Result<Paint, String> {
    let colors: Vec<&str> = inner.split(',').map(str::trim).collect();
    Ok(Paint::RadialGradient(RadialGradient {
        stops: parse_stops(&colors)?,
    }))
}

/// Resolve per-node styles: theme defaults overlaid by document rules.
pub fn resolve(diagram: &Diagram, styles: &StyleSet, theme: &Theme) -> Vec<ResolvedStyle> {
    diagram
        .nodes
        .iter()
        .map(|node| resolve_node(node, styles, theme))
        .collect()
}

fn resolve_node(node: &Node, styles: &StyleSet, theme: &Theme) -> ResolvedStyle {
    let mut resolved = ResolvedStyle {
        fill: theme.node_fill.clone(),
        stroke: theme.node_stroke.clone(),
        text: theme.node_text.clone(),
    };
    let Some(rule) = styles
        .rules
        .iter()
        .find(|r| Some(r.selector.as_str()) == node.label.as_deref())
    else {
        return resolved;
    };
    if let Some(fill) = &rule.style.fill {
        resolved.fill = fill.clone();
    }
    if let Some(stroke) = &rule.style.stroke {
        resolved.stroke = stroke.clone();
    }
    if let Some(text) = &rule.style.text {
        resolved.text = text.clone();
    }
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_colors_parse() {
        assert_eq!(
            Color::css("rebeccapurple"),
            Some(Color {
                r: 0x66,
                g: 0x33,
                b: 0x99,
                a: 0xff
            })
        );
        assert_eq!(Color::css("transparent"), Some(Color::TRANSPARENT));
    }

    #[test]
    fn rgb_normalizes_to_red() {
        assert_eq!(
            Color::css("rgb(255, 0, 0)"),
            Some(Color {
                r: 255,
                g: 0,
                b: 0,
                a: 255
            })
        );
    }

    #[test]
    fn hsv_parses() {
        assert!(Color::css("hsv(120, 100%, 100%)").is_some());
    }

    #[test]
    fn alpha_is_preserved() {
        let c = Color::css("rgba(255, 0, 0, 0.5)").unwrap();
        assert_eq!(c.a, 128);
        let hex = Color::css("#ff000080").unwrap();
        assert_eq!(hex.a, 128);
        assert_eq!(hex.r, 255);
    }

    #[test]
    fn linear_gradient_parses() {
        let paint = parse_paint("linear(90deg, red, blue)").unwrap();
        match paint {
            Paint::LinearGradient(g) => {
                assert_eq!(g.angle_degrees, 90.0);
                assert_eq!(g.stops.len(), 2);
                assert_eq!(g.stops[0].position, 0.0);
                assert_eq!(g.stops[1].position, 1.0);
            }
            other => panic!("expected linear gradient, got {other:?}"),
        }
    }

    #[test]
    fn style_rule_parses() {
        let styles = parse_styles(
            "@#agent {\n    fill: rebeccapurple;\n    stroke: navy;\n    text: white;\n}\n",
        )
        .unwrap();
        assert_eq!(styles.rules.len(), 1);
        assert_eq!(styles.rules[0].selector, "agent");
        assert!(matches!(styles.rules[0].style.fill, Some(Paint::Solid(_))));
    }

    #[test]
    fn explicit_annotation_overrides_theme() {
        let diagram = crate::model::Diagram {
            nodes: vec![
                crate::model::Node {
                    id: 0,
                    label: Some("a".to_string()),
                    text: "A".to_string(),
                },
                crate::model::Node {
                    id: 1,
                    label: None,
                    text: "B".to_string(),
                },
            ],
            edges: vec![],
        };
        let styles = parse_styles("@#a { fill: red; }\n").unwrap();
        let theme = Theme::default();
        let resolved = resolve(&diagram, &styles, &theme);
        assert_eq!(
            resolved[0].fill,
            Paint::Solid(Color {
                r: 255,
                g: 0,
                b: 0,
                a: 255
            })
        );
        assert_eq!(resolved[1].fill, theme.node_fill);
    }

    #[test]
    fn stroke_and_text_properties_apply() {
        let styles = parse_styles("@#a { stroke: navy; text: white; }").unwrap();
        let rule = &styles.rules[0].style;
        assert!(matches!(rule.stroke, Some(Paint::Solid(_))));
        assert!(matches!(rule.text, Some(Paint::Solid(_))));
        assert_eq!(rule.fill, None);
    }

    #[test]
    fn radial_gradient_parses() {
        let paint = parse_paint("radial(red, blue)").unwrap();
        assert!(matches!(paint, Paint::RadialGradient(_)));
    }

    #[test]
    fn gradient_needs_at_least_two_colors() {
        assert!(parse_paint("linear(90deg, red)").is_err());
        assert!(parse_paint("radial(red)").is_err());
    }

    #[test]
    fn linear_angle_must_be_degrees() {
        assert!(parse_paint("linear(90, red, blue)").is_err());
        assert!(parse_paint("linear(xdeg, red, blue)").is_err());
        assert!(parse_paint("linear(90deg)").is_err());
    }

    #[test]
    fn invalid_color_errors() {
        assert!(parse_paint("notacolor").is_err());
        assert!(parse_paint("linear(90deg, red, definitely-not-a-color)").is_err());
    }

    #[test]
    fn three_stop_gradient_interpolates_positions() {
        let paint = parse_paint("linear(90deg, red, green, blue)").unwrap();
        match paint {
            Paint::LinearGradient(g) => {
                assert_eq!(g.stops.len(), 3);
                assert_eq!(g.stops[0].position, 0.0);
                assert_eq!(g.stops[1].position, 0.5);
                assert_eq!(g.stops[2].position, 1.0);
            }
            other => panic!("expected linear gradient, got {other:?}"),
        }
    }

    #[test]
    fn unknown_property_errors() {
        assert!(parse_styles("@#a { foo: red; }").is_err());
    }

    #[test]
    fn missing_brace_errors() {
        assert!(parse_styles("@#a fill: red;").is_err());
    }

    #[test]
    fn unterminated_rule_errors() {
        assert!(parse_styles("@#a {\n  fill: red;").is_err());
    }

    #[test]
    fn empty_selector_errors() {
        assert!(parse_styles("@#{ fill: red; }").is_err());
    }

    #[test]
    fn empty_value_errors() {
        assert!(parse_styles("@#a { fill: ; }").is_err());
    }

    #[test]
    fn rule_for_unknown_node_is_ignored() {
        let diagram = crate::model::Diagram {
            nodes: vec![crate::model::Node {
                id: 0,
                label: None,
                text: "A".to_string(),
            }],
            edges: vec![],
        };
        let styles = parse_styles("@#ghost { fill: red; }").unwrap();
        let resolved = resolve(&diagram, &styles, &Theme::default());
        assert_eq!(resolved[0].fill, Theme::default().node_fill);
    }

    #[test]
    fn first_matching_rule_wins() {
        let diagram = crate::model::Diagram {
            nodes: vec![crate::model::Node {
                id: 0,
                label: Some("a".to_string()),
                text: "A".to_string(),
            }],
            edges: vec![],
        };
        let styles = parse_styles("@#a { fill: red; }\n@#a { fill: blue; }").unwrap();
        let resolved = resolve(&diagram, &styles, &Theme::default());
        assert_eq!(
            resolved[0].fill,
            Paint::Solid(Color {
                r: 255,
                g: 0,
                b: 0,
                a: 255
            })
        );
    }

    #[test]
    fn solid_css_for_gradient_uses_first_stop() {
        let paint = parse_paint("linear(90deg, red, blue)").unwrap();
        assert_eq!(paint.solid_css(), "#ff0000");
    }

    #[test]
    fn one_line_and_multi_line_rules_are_equivalent() {
        let one = parse_styles("@#a { fill: red; stroke: navy; }").unwrap();
        let multi = parse_styles("@#a {\n  fill: red;\n  stroke: navy;\n}\n").unwrap();
        assert_eq!(one, multi);
    }
}

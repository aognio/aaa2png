use crate::model::{Diagram, Direction, Edge, Node};

const ARROW_CHARS: &[char] = &['↓', 'v', 'V'];
const BAR_CHARS: &[char] = &['|', '│'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConnectorKind {
    None,
    Shaft,
    Arrow,
}

impl ConnectorKind {
    fn classify(line: &str) -> Self {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return ConnectorKind::None;
        }
        let is_connector = trimmed
            .chars()
            .all(|c| c.is_whitespace() || ARROW_CHARS.contains(&c) || BAR_CHARS.contains(&c));
        if !is_connector {
            return ConnectorKind::None;
        }
        if trimmed.chars().any(|c| ARROW_CHARS.contains(&c)) {
            ConnectorKind::Arrow
        } else {
            ConnectorKind::Shaft
        }
    }
}

pub fn parse(source: &str) -> Result<Diagram, String> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();

    let lines: Vec<&str> = source.lines().map(|l| l.trim_end()).collect();

    let first = lines.iter().position(|l| !l.trim().is_empty());
    let last = lines.iter().rposition(|l| !l.trim().is_empty());
    let (first, last) = match (first, last) {
        (Some(a), Some(b)) => (a, b),
        _ => return Err("no content found in source".to_string()),
    };

    let mut pending_from: Option<crate::model::NodeId> = None;
    let mut phase = ConnectorKind::None;

    for raw in &lines[first..=last] {
        let line = raw.trim();
        match ConnectorKind::classify(line) {
            ConnectorKind::None => {
                let id = nodes.len();
                let (text, label) = split_label(line);
                nodes.push(Node {
                    id,
                    label,
                    text: text.to_string(),
                });
                if let Some(from) = pending_from {
                    edges.push(Edge {
                        from,
                        to: id,
                        direction: Direction::Down,
                    });
                }
                pending_from = Some(id);
                phase = ConnectorKind::None;
            }
            kind => {
                if pending_from.is_none() {
                    return Err("connector has no preceding node".to_string());
                }
                match kind {
                    ConnectorKind::Shaft => {
                        if phase == ConnectorKind::Arrow {
                            return Err("unexpected connector: shaft after arrowhead".to_string());
                        }
                    }
                    ConnectorKind::Arrow => {
                        if phase == ConnectorKind::Arrow {
                            return Err("unexpected connector: duplicate arrowhead".to_string());
                        }
                    }
                    ConnectorKind::None => unreachable!(),
                }
                phase = kind;
            }
        }
    }

    if phase != ConnectorKind::None {
        return Err("connector has no following node".to_string());
    }

    Ok(Diagram { nodes, edges })
}

/// Split a trailing `{#id}` annotation from node text.
fn split_label(line: &str) -> (&str, Option<String>) {
    if let Some(open) = line.rfind("{#") {
        let after = &line[open + 2..];
        if let Some(name) = after.strip_suffix('}') {
            let name = name.trim();
            if !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
            {
                return (line[..open].trim(), Some(name.to_string()));
            }
        }
    }
    (line, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vertical_unicode_pipeline() {
        let diagram = parse("A\n↓\nB\n↓\nC").unwrap();
        assert_eq!(diagram.nodes.len(), 3);
        assert_eq!(diagram.edges.len(), 2);
        assert_eq!(diagram.nodes[0].text, "A");
        assert_eq!(diagram.nodes[2].text, "C");
        assert_eq!(diagram.edges[0].from, 0);
        assert_eq!(diagram.edges[0].to, 1);
        assert_eq!(diagram.edges[1].from, 1);
        assert_eq!(diagram.edges[1].to, 2);
    }

    #[test]
    fn parses_ascii_bar_arrow() {
        let diagram = parse("A\n|\nv\nB").unwrap();
        assert_eq!(diagram.nodes.len(), 2);
        assert_eq!(diagram.edges.len(), 1);
        assert_eq!(diagram.edges[0].from, 0);
        assert_eq!(diagram.edges[0].to, 1);
    }

    #[test]
    fn whitespace_is_forgiving() {
        let a = parse("Agent\n  ↓\nParser").unwrap();
        let b = parse("   Agent\n     ↓\n   Parser").unwrap();
        assert_eq!(a.nodes.len(), b.nodes.len());
        assert_eq!(a.edges.len(), b.edges.len());
    }

    #[test]
    fn edge_without_preceding_node_errors() {
        assert!(parse("↓\nAgent").is_err());
    }

    #[test]
    fn duplicate_arrowhead_errors() {
        assert!(parse("Agent\n↓\n↓\nParser").is_err());
    }

    #[test]
    fn words_containing_arrow_letters_are_text() {
        let diagram = parse("SVG\n↓\nresvg + tiny-skia").unwrap();
        assert_eq!(diagram.nodes.len(), 2);
        assert_eq!(diagram.nodes[0].text, "SVG");
        assert_eq!(diagram.nodes[1].text, "resvg + tiny-skia");
    }

    #[test]
    fn node_id_annotation_is_stripped_from_text() {
        let diagram = parse("Agent {#agent}\n↓\nParser").unwrap();
        assert_eq!(diagram.nodes[0].text, "Agent");
        assert_eq!(diagram.nodes[0].label.as_deref(), Some("agent"));
        assert_eq!(diagram.nodes[1].label, None);
    }

    #[test]
    fn mixed_connector_kinds_parse() {
        let diagram = parse("A\n|\nv\nB\n│\n↓\nC\nV\nD").unwrap();
        assert_eq!(diagram.nodes.len(), 4);
        assert_eq!(diagram.edges.len(), 3);
        assert_eq!((diagram.edges[0].from, diagram.edges[0].to), (0, 1));
        assert_eq!((diagram.edges[1].from, diagram.edges[1].to), (1, 2));
        assert_eq!((diagram.edges[2].from, diagram.edges[2].to), (2, 3));
    }

    #[test]
    fn shaft_chain_then_arrow_is_valid() {
        let diagram = parse("A\n|\n|\n|\nv\nB").unwrap();
        assert_eq!(diagram.nodes.len(), 2);
        assert_eq!(diagram.edges.len(), 1);
    }

    #[test]
    fn shaft_after_arrowhead_errors() {
        assert!(parse("A\nv\n|\nB").is_err());
    }

    #[test]
    fn trailing_arrow_without_target_errors() {
        assert!(parse("A\n↓").is_err());
        assert!(parse("A\nv").is_err());
    }

    #[test]
    fn trailing_shaft_without_target_errors() {
        assert!(parse("A\n|").is_err());
    }

    #[test]
    fn empty_source_errors() {
        assert!(parse("").is_err());
        assert!(parse("   \n\n  ").is_err());
    }

    #[test]
    fn malformed_label_stays_as_text() {
        let diagram = parse("Agent {#bad id}\n↓\nParser").unwrap();
        assert_eq!(diagram.nodes[0].text, "Agent {#bad id}");
        assert_eq!(diagram.nodes[0].label, None);
    }

    #[test]
    fn empty_label_braces_are_not_a_label() {
        let diagram = parse("Agent {#}\n↓\nParser").unwrap();
        assert_eq!(diagram.nodes[0].text, "Agent {#}");
        assert_eq!(diagram.nodes[0].label, None);
    }

    #[test]
    fn label_on_final_node_is_kept() {
        let diagram = parse("A\n↓\nB {#last}").unwrap();
        assert_eq!(diagram.nodes[1].text, "B");
        assert_eq!(diagram.nodes[1].label.as_deref(), Some("last"));
    }

    #[test]
    fn trailing_blank_lines_are_ignored() {
        let diagram = parse("A\n↓\nB\n\n\n").unwrap();
        assert_eq!(diagram.nodes.len(), 2);
        assert_eq!(diagram.edges.len(), 1);
    }
}

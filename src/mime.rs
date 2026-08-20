use mail_parser::{MessageParser, MimeHeaders, PartType};

/// A MIME multipart envelope carrying AAA source plus supplementary parts.
pub struct Envelope {
    pub aaa: String,
    pub style: Option<String>,
}

/// Conservative detection: a MIME document begins with a
/// `Content-Type: multipart/...` header declaring a boundary.
pub fn looks_like_mime(source: &str) -> bool {
    source
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| {
            let l = l.trim();
            l.starts_with("Content-Type:") && l.contains("multipart") && l.contains("boundary")
        })
        .unwrap_or(false)
}

/// Parse a MIME document, extracting the AAA part and any style part.
pub fn parse_envelope(source: &str) -> Result<Envelope, String> {
    let message = MessageParser::default()
        .parse(source.as_bytes())
        .ok_or("not a valid MIME document")?;

    let mut aaa: Option<String> = None;
    let mut style: Option<String> = None;

    for part in message.parts {
        let Some(ct) = part.content_type() else {
            continue;
        };
        if ct.ctype() != "text" {
            continue;
        }
        let subtype = ct.subtype().unwrap_or("");
        let body = match &part.body {
            PartType::Text(t) | PartType::Html(t) => t.to_string(),
            _ => continue,
        };
        match subtype {
            "x-aaa" => aaa = Some(body.trim_end().to_string()),
            "x-aaa-style" => style = Some(body.trim_end().to_string()),
            _ => {}
        }
    }

    let aaa = aaa.ok_or("MIME document has no text/x-aaa part")?;
    Ok(Envelope { aaa, style })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mime(aaa: &str, style: Option<&str>) -> String {
        let mut s = String::from(
            "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa; charset=utf-8\n\n",
        );
        s.push_str(aaa);
        s.push_str("\n\n");
        if let Some(st) = style {
            s.push_str("--b\nContent-Type: text/x-aaa-style\n\n");
            s.push_str(st);
            s.push_str("\n\n");
        }
        s.push_str("--b--");
        s
    }

    #[test]
    fn plain_aaa_is_not_mime() {
        assert!(!looks_like_mime("A\n↓\nB"));
    }

    #[test]
    fn leading_blank_lines_do_not_defeat_detection() {
        let s = "\n\nContent-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa\n\nA\n--b--";
        assert!(looks_like_mime(s));
    }

    #[test]
    fn non_multipart_content_type_is_not_mime() {
        let s = "Content-Type: text/plain\n\nA\n↓\nB";
        assert!(!looks_like_mime(s));
    }

    #[test]
    fn multipart_without_boundary_is_not_mime() {
        let s = "Content-Type: multipart/mixed\n\n--b\nContent-Type: text/x-aaa\n\nA\n--b--";
        assert!(!looks_like_mime(s));
    }

    #[test]
    fn parses_aaa_and_style_parts() {
        let env = parse_envelope(&mime("A\n↓\nB", Some("@#a { fill: red; }"))).unwrap();
        assert_eq!(env.aaa, "A\n↓\nB");
        assert_eq!(env.style.as_deref(), Some("@#a { fill: red; }"));
    }

    #[test]
    fn style_part_is_optional() {
        let env = parse_envelope(&mime("A\n↓\nB", None)).unwrap();
        assert_eq!(env.aaa, "A\n↓\nB");
        assert_eq!(env.style, None);
    }

    #[test]
    fn part_order_does_not_matter() {
        let s = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa-style\n\n@#a { fill: red; }\n\n--b\nContent-Type: text/x-aaa\n\nA\n↓\nB\n\n--b--";
        let env = parse_envelope(s).unwrap();
        assert_eq!(env.aaa, "A\n↓\nB");
        assert_eq!(env.style.as_deref(), Some("@#a { fill: red; }"));
    }

    #[test]
    fn missing_aaa_part_errors() {
        let s = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\nhello\n--b--";
        assert!(parse_envelope(s).is_err());
    }

    #[test]
    fn unknown_text_parts_are_ignored() {
        let s = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/x-aaa\n\nA\n\n--b\nContent-Type: text/plain\n\nignored\n\n--b--";
        let env = parse_envelope(s).unwrap();
        assert_eq!(env.aaa, "A");
        assert_eq!(env.style, None);
    }

    #[test]
    fn garbage_is_not_a_valid_envelope() {
        assert!(parse_envelope("this is not mime at all").is_err());
    }
}

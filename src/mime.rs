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
            "x-aaa" => aaa = Some(body),
            "x-aaa-style" => style = Some(body),
            _ => {}
        }
    }

    let aaa = aaa.ok_or("MIME document has no text/x-aaa part")?;
    Ok(Envelope { aaa, style })
}

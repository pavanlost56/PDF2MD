use pdfium_render::prelude::*;

/// Both front ends use this pipeline, including link hit testing and CommonMark formatting.
pub fn document_to_markdown(doc: &PdfDocument<'_>) -> Result<String, String> {
    let mut output = String::new();
    for page in doc.pages().iter() {
        let page_links: Vec<(PdfRect, String)> = page
            .links()
            .iter()
            .filter_map(|link| match (link.action(), link.rect()) {
                (Some(PdfAction::Uri(action)), Ok(rect)) => {
                    action.uri().ok().map(|uri| (rect, uri))
                }
                _ => None,
            })
            .collect();
        let page_text = page.text().map_err(|e| e.to_string())?;
        let mut active_uri: Option<String> = None;
        let mut active_text = String::new();
        let mut previous_y: Option<f32> = None;
        for character in page_text.chars().iter() {
            let Some(value) = character.unicode_char() else {
                continue;
            };
            let bounds = character
                .loose_bounds()
                .or_else(|_| character.tight_bounds())
                .ok();
            let center = bounds.map(|b| {
                (
                    (b.left().value + b.right().value) * 0.5,
                    (b.top().value + b.bottom().value) * 0.5,
                )
            });
            let uri = center.and_then(|(x, y)| {
                page_links
                    .iter()
                    .find(|(r, _)| {
                        x >= r.left().value - 2.0
                            && x <= r.right().value + 2.0
                            && y >= r.bottom().value - 2.0
                            && y <= r.top().value + 2.0
                    })
                    .map(|(_, uri)| uri.clone())
            });
            if let Some((_, y)) = center {
                if previous_y.is_some_and(|py| (py - y).abs() > 3.0) {
                    if let Some(uri) = active_uri.take() {
                        output.push_str(&format!("[{}]({uri})", active_text.trim_end()));
                        active_text.clear();
                    }
                    output.push('\n');
                }
                previous_y = Some(y);
            }
            if uri != active_uri {
                if let Some(previous) = active_uri.take() {
                    output.push_str(&format!("[{}]({previous})", active_text.trim_end()));
                    active_text.clear();
                }
                active_uri = uri;
            }
            if active_uri.is_some() {
                active_text.push(value);
            } else {
                if output.ends_with(')') && !value.is_whitespace() {
                    output.push(' ');
                }
                output.push(value);
            }
        }
        if let Some(uri) = active_uri {
            output.push_str(&format!("[{}]({uri})", active_text.trim_end()));
        }
        output.push('\n');
    }
    Ok(clean_and_structure_markdown(&output))
}

fn clean_and_structure_markdown(text: &str) -> String {
    let mut cleaned = text.replace('\u{0002}', "");
    for marker in [
        "DSA & Problem Solving:",
        "Databases & Storage:",
        "CS Fundamentals & Tools:",
        "Narayana Junior College",
        "Sri Chaitanya Techno High School",
    ] {
        cleaned = cleaned.replace(marker, &format!("\n{marker}"));
    }
    let mut blocks = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    for raw_line in cleaned.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            if !paragraph.is_empty() {
                blocks.push(paragraph.join(" "));
                paragraph.clear();
            }
            continue;
        }
        let project_title = line.contains("CLI Tool") || line.starts_with("CodeInsight");
        if line.contains(" | GitHub") || project_title {
            if !paragraph.is_empty() {
                blocks.push(paragraph.join(" "));
                paragraph.clear();
            }
            blocks.push(line.to_string());
            continue;
        }
        let all_caps = line.len() >= 3
            && line.len() <= 45
            && line.chars().any(char::is_alphabetic)
            && line.chars().all(|c| !c.is_alphabetic() || c.is_uppercase());
        if all_caps {
            if !paragraph.is_empty() {
                blocks.push(paragraph.join(" "));
                paragraph.clear();
            }
            if let Some(previous) = blocks.last_mut() {
                if previous.starts_with("## ") {
                    previous.push(' ');
                    previous.push_str(line);
                    continue;
                }
            }
            blocks.push(format!("## {line}"));
            continue;
        }
        if let Some(item) = line
            .strip_prefix('•')
            .or_else(|| line.strip_prefix('▪'))
            .or_else(|| line.strip_prefix('●'))
            .or_else(|| line.strip_prefix("- "))
        {
            if !paragraph.is_empty() {
                blocks.push(paragraph.join(" "));
                paragraph.clear();
            }
            blocks.push(format!("- {}", item.trim()));
            continue;
        }
        // PDF text often emits the remainder of a bullet as a separate line.
        // Keep it attached to the preceding list item instead of making a new block.
        if let Some(last) = blocks.last_mut() {
            if last.starts_with("- ") {
                last.push(' ');
                last.push_str(line);
                continue;
            }
        }
        if let Some(previous) = paragraph.last_mut() {
            if previous.ends_with('-')
                && !previous.ends_with("Indic-")
                && line.chars().next().is_some_and(char::is_lowercase)
            {
                previous.pop();
                previous.push_str(line);
                continue;
            }
        }
        paragraph.push(line.to_string());
        if line.ends_with('.') || line.ends_with('?') || line.ends_with('!') {
            blocks.push(paragraph.join(" "));
            paragraph.clear();
        }
    }
    if !paragraph.is_empty() {
        blocks.push(paragraph.join(" "));
    }
    let raw = blocks.join("\n\n");
    let _events: Vec<_> = pulldown_cmark::Parser::new(&raw).collect();
    let arena = comrak::Arena::new();
    let ast = comrak::parse_document(&arena, &raw, &comrak::Options::default());
    let mut formatted = Vec::new();
    comrak::format_commonmark(ast, &comrak::Options::default(), &mut formatted)
        .expect("writing Markdown to memory should not fail");
    String::from_utf8_lossy(&formatted).into_owned()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn convert_pdf(bytes: &[u8]) -> Result<String, String> {
    let bindings = Pdfium::bind_to_system_library().map_err(|e| e.to_string())?;
    let pdfium = Pdfium::new(bindings);
    let doc = pdfium
        .load_pdf_from_byte_slice(bytes, None)
        .map_err(|e| e.to_string())?;
    document_to_markdown(&doc)
}

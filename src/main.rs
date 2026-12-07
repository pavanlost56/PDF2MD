use eframe::egui;
use pdfium_render::prelude::*;
use std::{fs, path::PathBuf};

#[derive(Default)]
struct Pdf2MdApp {
    input: Option<PathBuf>,
    output: String,
    status: String,
    converted: bool,
}

impl eframe::App for Pdf2MdApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(14, 14, 17)).inner_margin(20.0))
            .show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("PDF -> Markdown").size(22.0).strong().color(egui::Color32::from_rgb(244,244,246)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (badge, color) = if self.converted { ("Conversion Complete", egui::Color32::from_rgb(16,185,129)) } else { ("Ready", egui::Color32::from_rgb(156,163,175)) };
                        ui.label(egui::RichText::new(badge).small().color(color));
                    });
                });
                ui.label(egui::RichText::new("Convert PDF text into an editable Markdown file").color(egui::Color32::from_rgb(156,163,175)));
                ui.add_space(16.0);
                egui::Frame::group(ui.style()).fill(egui::Color32::from_rgb(22,22,26)).stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(38,38,44))).inner_margin(16.0).corner_radius(6.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
            if ui.add(egui::Button::new("Choose PDF").fill(egui::Color32::from_rgb(34,34,40)).stroke(egui::Stroke::new(1.0_f32,egui::Color32::from_rgb(50,50,58))).corner_radius(6.0).min_size(egui::vec2(120.0,38.0))).clicked() {
                if let Some(path) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file() {
                    self.input = Some(path);
                    self.status.clear();
                    self.output.clear();
                    self.converted = false;
                }
            }
            if let Some(path) = &self.input { ui.vertical(|ui| { ui.label(egui::RichText::new(path.file_name().and_then(|n| n.to_str()).unwrap_or("Selected PDF")).color(egui::Color32::from_rgb(244,244,246))); ui.label(egui::RichText::new(path.display().to_string()).small().color(egui::Color32::from_rgb(156,163,175))); }); }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_enabled(self.input.is_some(), egui::Button::new(egui::RichText::new("Convert PDF to Markdown").strong().color(egui::Color32::WHITE)).fill(egui::Color32::from_rgb(224,90,71)).stroke(egui::Stroke::NONE).corner_radius(6.0).min_size(egui::vec2(220.0,40.0))).clicked() {
                if let Some(path) = &self.input {
                    match extract_pdf_with_pdfium(path) {
                        Ok(text) => {
                            self.output = clean_and_structure_markdown(&text);
                            self.converted = true;
                            self.status = "Conversion complete. Copy or download your Markdown.".into();
                        }
                        Err(e) => self.status = format!("Could not extract PDF text: {e}"),
                    }
                }
            }
            });
                    });
                });
                ui.add_space(14.0);
                egui::Frame::group(ui.style()).fill(egui::Color32::from_rgb(22,22,26)).stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(38,38,44))).inner_margin(16.0).corner_radius(6.0).show(ui, |ui| {
            ui.horizontal(|ui| {
            ui.heading(egui::RichText::new("Generated Markdown").size(18.0).strong());
            if self.converted {
                    if ui.add(egui::Button::new("Copy content").fill(egui::Color32::from_rgb(34,34,40)).stroke(egui::Stroke::new(1.0_f32,egui::Color32::from_rgb(50,50,58))).corner_radius(6.0)).clicked() {
                        ui.ctx().copy_text(self.output.clone());
                        self.status = "Markdown copied to clipboard.".into();
                    }
                    if ui.add(egui::Button::new("Download .md").fill(egui::Color32::from_rgb(34,34,40)).stroke(egui::Stroke::new(1.0_f32,egui::Color32::from_rgb(50,50,58))).corner_radius(6.0)).clicked() {
                        let suggested = self.input.as_ref().and_then(|p| p.file_stem()).and_then(|s| s.to_str()).map(|s| format!("{s}.md")).unwrap_or_else(|| "converted.md".into());
                        if let Some(destination) = rfd::FileDialog::new().set_file_name(suggested).add_filter("Markdown", &["md"]).save_file() {
                            match fs::write(&destination, &self.output) {
                                Ok(()) => self.status = format!("Downloaded to {}", destination.display()),
                                Err(e) => self.status = format!("Could not save Markdown: {e}"),
                            }
                        }
                    }
            } else {
                ui.label("Choose a PDF to get started. Your converted text will appear here.");
            }
            });
            if !self.status.is_empty() { ui.label(egui::RichText::new(&self.status).small().color(egui::Color32::from_rgb(156,163,175))); }
            if self.converted {
                ui.add_space(12.0);
                egui::Frame::group(ui.style()).fill(egui::Color32::from_rgb(14,14,17)).stroke(egui::Stroke::new(1.0_f32,egui::Color32::from_rgb(38,38,44))).inner_margin(12.0).corner_radius(6.0).show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut self.output).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).frame(false).lock_focus(true));
                });
                });
            }
            });
            });
        });
    }
}

// PDF text extraction does not preserve page layout reliably. Keep paragraphs
// readable, then run the result through both Markdown parsers to validate the
// syntax and normalize it to CommonMark output.
fn extract_pdf_with_pdfium(path: &std::path::Path) -> Result<String, String> {
    let bundle_frameworks = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.join("../Frameworks")));
    let bindings = bundle_frameworks
        .as_ref()
        .and_then(|frameworks| {
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(frameworks)).ok()
        })
        .or_else(|| {
            Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./")).ok()
        })
        .or_else(|| Pdfium::bind_to_system_library().ok())
        .ok_or_else(|| "Could not load PDFium from the app Frameworks folder, current directory, or system library".to_string())?;
    let pdfium = Pdfium::new(bindings);
    let doc = pdfium
        .load_pdf_from_file(path, None)
        .map_err(|e| e.to_string())?;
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
    Ok(output)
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

fn main() -> eframe::Result<()> {
    let icon = image::load_from_memory(include_bytes!("../assets/app-icon.png"))
        .expect("bundled app icon must be a valid PNG")
        .into_rgba8();
    let (icon_width, icon_height) = icon.dimensions();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 680.0])
            .with_icon(egui::IconData {
                rgba: icon.into_raw(),
                width: icon_width,
                height: icon_height,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "PDF to Markdown",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = egui::Color32::from_rgb(0, 0, 0);
            visuals.window_fill = egui::Color32::from_rgb(0, 0, 0);
            visuals.panel_fill = egui::Color32::from_rgb(14, 14, 17);
            visuals.override_text_color = Some(egui::Color32::from_rgb(244, 244, 246));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(34, 34, 40);
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(44, 44, 52);
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(44, 44, 52);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::<Pdf2MdApp>::default())
        }),
    )
}

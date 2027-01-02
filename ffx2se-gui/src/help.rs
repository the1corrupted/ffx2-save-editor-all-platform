//! The Help window: how the editor behaves, one topic per tab or window, from `help.md`. It shows the few kinds of
//! Markdown that the file uses: headings, bullets, **bold** and `code`.

use crate::palette;
use crate::pop_out::Look;
use crate::widgets::{self, NORMAL};
use crate::App;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, FontFamily, FontId, Ui};

const LOOK: Look = Look { id: "help", title: "FFX-2 Save Editor Help", size: [760.0, 540.0], min: [480.0, 300.0] };

#[derive(Default)]
pub struct State {
    pub open: bool,
    topic: usize,
}

impl State {
    /// Open at a topic.
    pub fn open_at(&mut self, title: &str) {
        self.open = true;
        self.topic = topics().position(|(t, _)| t.eq_ignore_ascii_case(title)).unwrap_or(0);
    }
}

#[cfg(test)]
pub fn has_topic(title: &str) -> bool {
    topics().any(|(t, _)| t.eq_ignore_ascii_case(title))
}

/// The title of each topic with its lines.
fn topics() -> impl Iterator<Item = (&'static str, &'static str)> {
    let text = include_str!("help.md").trim_start_matches("# ");
    text.split("\n# ").filter_map(|t| t.split_once('\n'))
}

impl App {
    pub fn help_window(&mut self, ctx: &egui::Context) {
        if self.help.open {
            let open = self.pop_out(ctx, &LOOK, |app, ui| show(ui, &mut app.help));
            self.help.open &= open;
        }
    }
}

pub fn show(ui: &mut Ui, st: &mut State) {
    egui::Panel::left("topics").resizable(false).exact_size(150.0).show(ui, |ui| {
        for (i, (title, _)) in topics().enumerate() {
            if widgets::list_row(ui, st.topic == i, title).clicked() {
                st.topic = i;
            }
        }
    });
    egui::CentralPanel::default().show(ui, |ui| {
        let Some((title, text)) = topics().nth(st.topic) else { return };
        ui.label(crate::widgets::heading(title));
        // One scroll position for each topic, so a new one starts at its top.
        egui::ScrollArea::vertical().id_salt(st.topic).auto_shrink([false; 2]).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 12.0);
            for line in text.lines().filter(|l| !l.is_empty()) {
                draw(ui, line);
            }
        });
    });
}

/// A document with lines that are broken at some width, quotes and links.
pub fn document(ui: &mut Ui, text: &str) {
    for line in paragraphs(text) {
        draw(ui, &line);
    }
}

/// Each paragraph as one line, as `draw` takes them.
fn paragraphs(text: &str) -> Vec<String> {
    let mut all = vec![String::new()];
    for line in text.lines().map(|l| l.trim_start_matches('>').trim()) {
        match all.last_mut() {
            Some(last) if !line.is_empty() && !last.is_empty() => *last += &format!(" {line}"),
            Some(last) if !line.is_empty() => *last = line.into(),
            _ => all.push(String::new()),
        }
    }
    all.iter().filter(|p| !p.is_empty()).map(|p| plain_links(p)).collect()
}

/// `[text](address)` as the address if it is one on the web, and else as the text. Marks for *italics* go.
fn plain_links(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, name, address, after)) = rest.split_once('[').and_then(|(before, r)| {
        let (name, r) = r.split_once("](")?;
        let (address, after) = r.split_once(')')?;
        Some((before, name, address, after))
    }) {
        out += before;
        out += name;
        if address.starts_with("https:") {
            out += &format!(" ({address})");
        }
        rest = after;
    }
    (out + rest).replace("**", "\0").replace('*', "").replace('\0', "**")
}

fn draw(ui: &mut Ui, line: &str) {
    if let Some(heading) = line.strip_prefix("## ").or(line.strip_prefix("### ")) {
        ui.add_space(8.0);
        ui.label(widgets::subheading(heading));
    } else if let Some(point) = line.strip_prefix("- ") {
        ui.horizontal_top(|ui| {
            // The same height for short points and wrapped ones.
            ui.spacing_mut().interact_size.y = 0.0;
            ui.label("•");
            ui.add(egui::Label::new(styled(point)).wrap());
        });
    } else {
        ui.label(styled(line));
        ui.add_space(4.0);
    }
}

/// Text with its **bold** and `code` parts.
pub fn styled(text: &str) -> LayoutJob {
    let mut job = LayoutJob::default();
    let (body, code) = (FontId::proportional(NORMAL), FontId::monospace(NORMAL));
    let bold = FontId::new(NORMAL, FontFamily::Name(widgets::BOLD.into()));
    for (i, part) in text.split("**").enumerate() {
        let is_bold = i % 2 == 1;
        let color = if is_bold { palette::TEXT } else { palette::SUBTEXT1 };
        for (j, piece) in part.split('`').enumerate() {
            let font = match (j % 2 == 1, is_bold) {
                (true, _) => &code,
                (_, true) => &bold,
                _ => &body,
            };
            job.append(piece, 0.0, TextFormat::simple(font.clone(), color));
        }
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_topic_has_text_that_the_window_can_show() {
        assert_eq!(topics().next().unwrap().0, "Files and Saving");
        assert!(topics().count() >= 10);
        for (title, text) in topics() {
            assert!(!title.contains('#') && !text.trim().is_empty(), "{title}");
            for line in text.lines() {
                assert!(!line.starts_with("###") && !line.starts_with(' ') && !line.contains("]("), "{line}");
                assert_eq!(line.matches("**").count() % 2, 0, "{line}");
                // Bold is for names and terms, never for sentences.
                for bold in line.split("**").skip(1).step_by(2) {
                    assert!(!bold.ends_with('.') && bold.split(' ').count() <= 4, "{bold}");
                }
                assert_eq!(line.matches('`').count() % 2, 0, "{line}");
            }
        }
    }

    #[test]
    fn the_notices_are_shown_without_marks() {
        let text = "# A\n\n> Two *lines*\n> here, [this](b.md) and\n> [that](https://x.y/z).";
        assert_eq!(paragraphs(text), ["# A", "Two lines here, this and that (https://x.y/z)."]);
        for p in paragraphs(include_str!("../../THIRD_PARTY_NOTICES.md")) {
            assert!(!p.contains("](") && !p.contains('>') && p.matches('`').count() % 2 == 0, "{p}");
        }
    }

    #[test]
    fn bold_marks_become_the_bold_font() {
        assert_eq!(styled("a **b** `c`").text, "a b c");
        assert_eq!(styled("a **b** `c`").sections[1].format.font_id.family, FontFamily::Name(widgets::BOLD.into()));
    }
}

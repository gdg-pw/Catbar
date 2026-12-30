use ratatui::text::Span;

const INNER: usize = 45;
const MARGIN: &str = "  ";

const DESCRIPTION: &str = "Description:";
const CONTEXT: &str = "Context:";
/// Section labels, which the history draws in orange.
pub const LABELS: [&str; 2] = [DESCRIPTION, CONTEXT];

/// Table with the name centered on top, then the description and the context below it.
pub fn model_table(name: &str, description: &str, context: &str) -> String {
    let edge = "─".repeat(INNER);
    let mut rows = vec![format!("╭{edge}╮")];
    for line in wrap(name, INNER - 2) {
        rows.push(format!("│{}│", center(&line, INNER)));
    }
    for (label, text) in [(DESCRIPTION, description), (CONTEXT, context)] {
        rows.push(format!("├{edge}┤"));
        rows.push(format!("│{}│", pad(label, INNER)));
        for line in wrap(text, INNER - 2 - MARGIN.len()) {
            rows.push(format!("│{}│", pad(&format!("{MARGIN}{line}"), INNER)));
        }
    }
    rows.push(format!("╰{edge}╯"));
    rows.join("\n")
}

fn width(text: &str) -> usize {
    Span::raw(text).width()
}

fn pad(text: &str, size: usize) -> String {
    format!(" {text}{}", " ".repeat(size.saturating_sub(width(text) + 1)))
}

fn center(text: &str, size: usize) -> String {
    let space = size.saturating_sub(width(text));
    let left = space / 2;
    format!("{}{text}{}", " ".repeat(left), " ".repeat(space - left))
}

/// Wraps at spaces; words longer than `max` are cut.
fn wrap(text: &str, max: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for source_line in text.split('\n') {
        let mut line = String::new();
        for word in source_line.split_whitespace() {
            if !line.is_empty() {
                if width(&line) + 1 + width(word) > max {
                    lines.push(std::mem::take(&mut line));
                } else {
                    line.push(' ');
                }
            }
            for ch in word.chars() {
                if width(&line) + width(&ch.to_string()) > max {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(ch);
            }
        }
        lines.push(line);
    }
    lines
}

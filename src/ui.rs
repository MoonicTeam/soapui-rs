use eframe::egui;

pub fn simple_lua_highlight(job: &mut egui::text::LayoutJob, text: &str, dark_mode: bool) {
    let color = if dark_mode {
        egui::Color32::LIGHT_GRAY
    } else {
        egui::Color32::DARK_GRAY
    };
    let keyword_color = egui::Color32::from_rgb(180, 100, 200);
    let string_color = egui::Color32::from_rgb(100, 200, 100);
    let comment_color = egui::Color32::from_rgb(100, 100, 100);
    let font_id = egui::FontId::monospace(14.0);

    let keywords = [
        "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
        "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
    ];

    let mut chars = text.char_indices().peekable();
    let mut last_idx = 0;

    while let Some((idx, c)) = chars.next() {
        if c == '-' && chars.peek().map(|&(_, c)| c) == Some('-') {
            if idx > last_idx {
                job.append(
                    &text[last_idx..idx],
                    0.0,
                    egui::TextFormat {
                        font_id: font_id.clone(),
                        color,
                        ..Default::default()
                    },
                );
            }
            let end = text[idx..].find('\n').map(|i| idx + i).unwrap_or(text.len());
            job.append(
                &text[idx..end],
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: comment_color,
                    ..Default::default()
                },
            );
            last_idx = end;
            while let Some(&(i, _)) = chars.peek() {
                if i < end {
                    chars.next();
                } else {
                    break;
                }
            }
        } else if c == '"' || c == '\'' {
            if idx > last_idx {
                job.append(
                    &text[last_idx..idx],
                    0.0,
                    egui::TextFormat {
                        font_id: font_id.clone(),
                        color,
                        ..Default::default()
                    },
                );
            }
            let quote = c;
            let mut end = idx + 1;
            let mut escaped = false;
            for (i, ch) in text[idx + 1..].char_indices() {
                end = idx + 1 + i;
                if !escaped && ch == quote {
                    end += 1;
                    break;
                }
                if ch == '\\' {
                    escaped = !escaped;
                } else {
                    escaped = false;
                }
            }
            job.append(
                &text[idx..end],
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: string_color,
                    ..Default::default()
                },
            );
            last_idx = end;
            while let Some(&(i, _)) = chars.peek() {
                if i < end {
                    chars.next();
                } else {
                    break;
                }
            }
        } else if c.is_alphabetic() || c == '_' {
            if idx > last_idx {
                job.append(
                    &text[last_idx..idx],
                    0.0,
                    egui::TextFormat {
                        font_id: font_id.clone(),
                        color,
                        ..Default::default()
                    },
                );
            }
            let mut end = idx + 1;
            for (i, ch) in text[idx + 1..].char_indices() {
                if !ch.is_alphanumeric() && ch != '_' {
                    break;
                }
                end = idx + 1 + i + 1;
            }
            let word = &text[idx..end];
            let word_color = if keywords.contains(&word) {
                keyword_color
            } else {
                color
            };
            job.append(
                word,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: word_color,
                    ..Default::default()
                },
            );
            last_idx = end;
            while let Some(&(i, _)) = chars.peek() {
                if i < end {
                    chars.next();
                } else {
                    break;
                }
            }
        }
    }
    if last_idx < text.len() {
        job.append(
            &text[last_idx..],
            0.0,
            egui::TextFormat {
                font_id: font_id.clone(),
                color,
                ..Default::default()
            },
        );
    }
}

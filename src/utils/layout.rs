/// One line of `text`, truncated if needed and padded to exactly `width` columns.
pub fn horizontal_padding(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let mut chars: Vec<char> = text.chars().collect();
    if chars.len() > width {
        if width <= 3 {
            chars.truncate(width);
        } else {
            chars.truncate(width - 3);
            chars.extend(['.', '.', '.']);
        }
    }
    let content: String = chars.into_iter().collect();
    let pad = width - content.chars().count();
    let left = pad / 2;
    let right = pad - left;
    format!("{}{}{}", " ".repeat(left), content, " ".repeat(right))
}

/// `\n` padding to vertically center `content_lines` in a terminal of `height` rows.
pub fn vertical_padding(height: usize, content_lines: usize) -> (String, String) {
    if content_lines == 0 || height <= content_lines {
        return (String::new(), String::new());
    }
    let slack = height - content_lines;
    let top = slack / 2;
    let bottom = slack - top;
    ("\n".repeat(top), "\n".repeat(bottom))
}

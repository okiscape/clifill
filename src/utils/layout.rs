/// `\n` padding to vertically center `content_lines` in a terminal of `height` rows.
pub fn vertical_padding(height: usize, content_lines: usize) -> (String, String) {
    if content_lines == 0 || height < content_lines {
        return (String::new(), String::new());
    }
    let slack = height - content_lines;
    let top = slack / 2;
    let bottom = slack - top;
    ("\n".repeat(top), "\n".repeat(bottom))
}
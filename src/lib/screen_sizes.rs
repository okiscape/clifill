pub fn main() -> Result<(usize, usize), String> {
    let (terminal_width, terminal_height) = (
        usize::try_from(termion::terminal_size().unwrap().0).unwrap(),
        usize::try_from(termion::terminal_size().unwrap().1).unwrap(),
    );

    return Ok((terminal_width, terminal_height));
}

pub fn main() -> Result<(usize, usize), String> {
    return Ok((
        usize::try_from(termion::terminal_size().unwrap().0).unwrap(),
        usize::try_from(termion::terminal_size().unwrap().1).unwrap(),
    ));
}

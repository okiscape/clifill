use std::{
    io::{self, Write},
    thread::sleep,
    time::Duration,
};

use crate::utils::screen_sizes;

pub fn show_help() {
    println!(
        "help effect: sin
terminal full-width sinusoid

available arguments:
  -period [STRING] - replaces sin period"
    )
}

pub fn main() {
    let period: Vec<_> = "⠒⠒⠉⠉⠉⠉⠒⠒⠤⠤⣀⣀⣀⣀⠤⠤"
        .chars()
        .into_iter()
        .map(|c| c.to_string())
        .collect();
    let period_len = period.len();
    let mut offset = 0;

    let terminal_width = usize::try_from(screen_sizes::main().unwrap().0).unwrap();
    let terminal_width_trail = terminal_width % period_len;

    loop {
        if &offset >= &period_len {
            offset = 0
        }

        let rotated: Vec<String> = [&period[offset..], &period[..offset]].concat();

        let mut current_period = rotated.join("").repeat(terminal_width / period_len);

        if (terminal_width_trail) != 0 {
            current_period += &rotated[..terminal_width_trail].join("")
        }

        print!("{}\r", current_period);
        io::stdout().flush().unwrap();

        offset += 1;
        sleep(Duration::from_millis(100));
    }
}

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
  -period [STRING] - replaces sin period
  -offset [INTEGER] - per-lines periods offset"
    )
}

const DEFAULT_PERIOD: &str = "⠒⠒⠉⠉⠉⠉⠒⠒⠤⠤⣀⣀⣀⣀⠤⠤";

fn period_from_str(s: &str) -> Vec<String> {
    s.chars().map(|c| c.to_string()).collect()
}

fn tiled_line(period: &[String], period_len: usize, width: usize, phase: usize) -> String {
    let phase = phase % period_len;
    let rotated: Vec<String> = [&period[phase..], &period[..phase]].concat();
    let trail = width % period_len;
    let mut line = rotated.join("").repeat(width / period_len);
    if trail != 0 {
        line += &rotated[..trail].join("");
    }
    line
}

pub fn main(args: &Vec<String>) {
    let mut period = period_from_str(DEFAULT_PERIOD);
    let mut line_offset = 0usize;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-period" if i + 1 < args.len() => {
                period = period_from_str(&args[i + 1]);
                i += 2;
                continue;
            }
            "-offset" if i + 1 < args.len() => {
                if let Ok(n) = args[i + 1].parse::<usize>() {
                    line_offset = n;
                }
                i += 2;
                continue;
            }
            _ => {}
        }
        i += 1;
    }

    if period.is_empty() {
        period = period_from_str(DEFAULT_PERIOD);
    }

    let period_len = period.len();

    let (terminal_width, terminal_height) = screen_sizes::main().unwrap();
    if terminal_height == 0 {
        return;
    }

    let mut frame = 0usize;

    loop {
        let mut screen = String::with_capacity(terminal_width * terminal_height + terminal_height);
        for y in 0..terminal_height {
            if y > 0 {
                screen.push('\n');
            }
            let phase = frame + y * line_offset;
            screen.push_str(&tiled_line(&period, period_len, terminal_width, phase));
        }

        print!("\x1b[2J\x1b[H{screen}");
        io::stdout().flush().unwrap();

        frame += 1;
        sleep(Duration::from_millis(100));
    }
}

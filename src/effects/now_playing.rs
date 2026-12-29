use std::{
    io::{self, Write},
    thread::sleep,
    time::Duration,
};

use crate::utils::{layout, screen_sizes};

pub fn show_help() {
    println!(
        "help effect: now playing
currently playing track info (playerctl)

no available arguments"
    )
}

pub fn main(_: &Vec<String>) {
    loop {
        let (terminal_width, terminal_height) = screen_sizes::main().unwrap();

        if terminal_height == 0 {
            println!("error: the terminal is too small!");
            break;
        }
        let (indent_top, indent_bottom) = layout::vertical_padding(terminal_height, 1);

        let metadata = playerctl::PlayerCtl::metadata();

        let position = playerctl::PlayerCtl::position_get();
        let length = playerctl::PlayerCtl::length_get();

        if metadata.artist == "".to_string() && metadata.title == "".to_string() {
            println!("error: artist and title is null");
            break;
        }

        let length_hours = length / 3600.0;
        let length_hours_add = match length_hours.floor() {
            0.0 => String::from(""),
            _ => format!("{:02}:", length_hours.floor()),
        };

        let length_minutes = (&length / 60.0) % 60.0;
        let length_seconds = &length % 60.0;

        let length_formatted = format!(
            "{}{:02}:{:02}",
            length_hours_add,
            length_minutes.floor(),
            length_seconds.floor()
        );

        let position_hours = position / 3600.0;
        let position_hours_add = match position_hours.floor() {
            0.0 => String::from(""),
            _ => format!("{:02}:", position_hours.floor()),
        };
        let position_minutes = (&position / 60.0) % 60.0;
        let position_seconds = &position % 60.0;

        let position_formatted = format!(
            "{}{:02}:{:02}",
            position_hours_add,
            position_minutes.floor(),
            position_seconds.floor()
        );

        let artist_title_formatted = format!("{} - {}", metadata.artist, metadata.title);
        let position_length_formatted = format!("{} - {}", position_formatted, length_formatted);

        let track_info = format!(
            "{} // {}",
            artist_title_formatted, position_length_formatted
        );

        let line = layout::horizontal_padding(&track_info, terminal_width);
        print!("\x1b[2J\x1b[H{indent_top}{line}{indent_bottom}");
        io::stdout().flush().unwrap();

        sleep(Duration::from_millis(500));
    }
}

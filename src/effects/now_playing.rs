use std::{thread::sleep, time::Duration};

use crate::utils::{layout, screen_sizes};

pub fn show_help() {
    println!(
        "help effect: now playing
currently playing track info (playerctl)

no available arguments"
    )
}

pub fn main(_: &Vec<String>) {
    let (terminal_width, terminal_height) = screen_sizes::main().unwrap();

    if terminal_height == 0 {
        println!("the terminal is too small!");
        return;
    }

    loop {
        let (indent_top, indent_bottom) = layout::vertical_padding(terminal_height, 1);

        let metadata = playerctl::PlayerCtl::metadata();

        if metadata.artist == "".to_string() && metadata.title == "".to_string() {
            println!("error: artist and title is null");
            break;
        }

        let artist_title_formatted = format!("{} - {}", metadata.artist, metadata.title);
        let position_length_formatted = format!("{} - {}", "1:20", "3:39");

        let track_info = format!(
            "{} // {}",
            artist_title_formatted, position_length_formatted
        );

        let pad = terminal_width
            .saturating_sub(track_info.len())
            .saturating_div(2);
        let space_left = " ".repeat(pad);
        let space_right = " ".repeat(pad);

        print!("{indent_top}");
        print!("{}{}{}\r", space_left, track_info, space_right);
        print!("{indent_bottom}");

        sleep(Duration::from_millis(500));
    }
}

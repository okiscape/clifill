use std::{thread::sleep, time::Duration};

use crate::utils::screen_sizes;

pub fn main(_: &Vec<String>) {
    let (terminal_width, _) = screen_sizes::main().unwrap();

    loop {
        let metadata = playerctl::PlayerCtl::metadata();

        let artist_title_formatted = format!("{} - {}", metadata.artist, metadata.title);
        let position_length_formatted = format!("{} - {}", "1:20", "3:39");

        let track_info = format!(
            "{} // {}",
            artist_title_formatted, position_length_formatted
        );

        let space_left = " ".repeat(terminal_width / 2 - track_info.len() / 2);
        let space_right = " ".repeat(terminal_width / 2 - track_info.len() / 2);

        print!("{}{}{}\r", space_left, track_info, space_right);

        sleep(Duration::from_millis(500));
    }
}

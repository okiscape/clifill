use crate::{effects, entrypoints};

pub fn show_help(args: &Vec<String>) {
    match args {
        argvec if argvec.is_empty() => println!(
            "help: effects
usage: clifill help effects [effect name]

available effects:
  sin         - full-width sinusiod
  now_playing - currently playing track info (playerctl)"
        ),
        _ => match args[0].as_str() {
            "sin" => effects::sin::show_help(),
            "now_playing" => effects::now_playing::show_help(),
            _ => println!("error: unknown effect help section"),
        },
    }
}

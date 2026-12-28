use crate::{effects, entrypoints};

pub fn show_help(args: &Vec<String>) {
    match args {
        argvec if argvec.is_empty() => println!(
            "clifill - gallery of cli fillers for screenshots
Available commands:
  show - displays available effect
  effects - effects help

Sources: https://github.com/okiscape/clifill"
        ),
        _ => match args[0].as_str() {
            "effects" => effects::help::show_help(&args[1..].to_vec()),
            "show" => entrypoints::show::help(),
            _ => println!("error: unknown help section"),
        },
    }
}

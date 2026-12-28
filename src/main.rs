use std::env;
mod effects;
mod entrypoints;
mod utils;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!(
            "clifill - gallery of cli fillers for screenshots

Sources: https://github.com/okiscape/clifill"
        );
        return;
    } else {
        match args[1].as_str() {
            "show" => match args.len() {
                2 => println!(
                    "error: enter effect name
see all available effects: clifill help effects"
                ),
                _ => entrypoints::show::show_entry(&args[2], &args[3..].to_vec()),
            },
            _ => entrypoints::help::show_help(&args[2..].to_vec()),
        }
    }
}

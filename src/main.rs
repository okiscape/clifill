use std::env;
mod effects;
mod entrypoints;
mod lib;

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
                2 => println!("what?"),
                _ => entrypoints::show::show_entry(&args[2]),
            },
            _ => entrypoints::help::show_help(),
        }
    }
}

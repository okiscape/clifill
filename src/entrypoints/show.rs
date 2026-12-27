use crate::effects;

pub fn show_entry(effect_name: &str, args: &Vec<String>) {
    match effect_name {
        "sin" => effects::sin::main(),
        "now_playing" => effects::now_playing::main(args),
        _ => println!("effect was not found"),
    }
}

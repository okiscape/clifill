use crate::effects;

pub fn help() {
    println!(
        "help: show
usage: clifill show [effect name] [clifill/effect options]

available arguments:
  -period [STRING] - replaces sin period

available effects:
  sin         - full-width sinusiod
  now_playing - currently playing track info (playerctl)"
    )
}

pub fn show_entry(effect_name: &str, args: &Vec<String>) {
    match effect_name {
        "sin" => effects::sin::main(),
        "now_playing" => effects::now_playing::main(args),
        _ => println!(
            "error: effect was not found

            see all available effects: clifill help show"
        ),
    }
}

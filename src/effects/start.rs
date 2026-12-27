use super::sin;

pub fn start_effect(effect_name: &str) {
    match effect_name {
        "sin" => sin::main(),
        _ => println!("effect was not found"),
    }
}

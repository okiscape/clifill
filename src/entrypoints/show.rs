use crate::effects;

pub fn show_entry(effect_name: &str) {
    effects::start::start_effect(effect_name);
}

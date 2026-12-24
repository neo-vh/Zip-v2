use std::collections::HashMap;

pub fn warn(text: String, panel_texts: &mut HashMap<String, String>) {
    let old_text = panel_texts.entry("warnings".into()).or_default();
    *old_text = format!("{old_text}\n{text}");

}
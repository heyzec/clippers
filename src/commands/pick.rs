use crate::core::{clipboard::create_clipboard, manager::Manager};
use std::io::{self, Read};

pub fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    // Extract ID, ignoring parts after '|'
    let id_str = input.split('|').next().unwrap().trim();

    let id: u32 = id_str
        .parse()
        .map_err(|e| format!("Invalid entry ID ({}): {}", id_str, e))?;

    let (manager, _) = Manager::get_manager();
    let entry = manager
        .retrieve(id)
        .ok_or_else(|| format!("Entry with ID {} not found in history", id))?;

    let types = entry
        .contents
        .keys()
        .map(|mime| {
            let content = entry
                .get_content(mime.clone())
                .expect(&format!("Missing content for MIME type: {}", mime));
            (mime.clone(), content)
        })
        .collect();

    let mut clipboard = create_clipboard()?;
    clipboard.set_types(&types)?;

    Ok(())
}

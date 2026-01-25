use crate::core::manager::Manager;

pub fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let (manager, _) = Manager::get_manager();
    let entries = manager.list_history();

    for entry in entries.iter() {
        let display_content = if let Some(text_content) = entry.get_text_content() {
            text_content
        } else {
            entry.get_binary_info()
        };

        // TODO: Configure separator from command line argument
        print!("{}|{}:::", entry.id, display_content);
    }

    Ok(())
}

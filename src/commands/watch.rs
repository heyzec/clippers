use std::fs::{self, File};
use fs2::FileExt;

use crate::core::clipboard::create_clipboard;
use crate::core::manager::Manager;
use crate::core::entry::Entry;
use crate::utils::paths;

pub fn execute() -> Result<(), Box<dyn std::error::Error>> {
    // Enforce single instance: lock is held for the life of this process and
    // automatically released by the kernel on exit (even unclean).
    let lock_path = paths::get_watch_lock_path()?;
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let lock_file = File::create(&lock_path)?;
    lock_file.try_lock_exclusive().map_err(|_| {
        "Another clippers watch process is already running."
    })?;

    let mut clipboard = create_clipboard()?;

    let (mut manager, created) = Manager::get_manager();
    if created {
        println!("No existing clipboard history found, starting fresh.");
    }

    println!("Starting clipboard monitor...");

    #[cfg(target_os = "linux")]
    {
        // Discard the first detection from initial clipboard
        let _ = clipboard.wait();
    }

    loop {
        clipboard.wait().map_err(|e| {
            eprintln!("Error waiting for clipboard change: {}", e);
            e
        })?;

        let types = clipboard.list_types();

        let mut entry = Entry::new();
        for content_type in &types {
            let content = clipboard
                .get_by_type(content_type)
                .expect("Failed to get content");
            entry.set_content(content_type, content);
        }

        if entry.contents.is_empty() {
            println!("No valid content to store.");
            continue;
        }
        let entry = manager.notify(entry);
        println!("Stored clipboard entry with {} types (id={}, hash={})", types.len(), entry.id, entry.hash());
    }
}

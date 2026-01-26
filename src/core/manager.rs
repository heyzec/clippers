use crate::core::entry::Entry;
use crate::core::store::{self, History};
use std::ops::Deref;
use std::{
    collections::{HashMap, VecDeque},
    rc::Rc,
};

pub struct Manager {
    // primary data structures (kept in History)
    by_time: VecDeque<Rc<Entry>>, // in order of Entry.timestamp
    highest_id: u32,              // currently maintained but unused
    // auxiliary data structures (not in History)
    id_to_entry: HashMap<u32, Rc<Entry>>, // faster retrieval by id
    hash_to_entry: HashMap<u32, Rc<Entry>>, // faster detection of duplicates
}

impl Manager {
    pub fn get_manager() -> (Self, bool) {
        let (history, created) = store::load().unwrap();

        let mut manager = Manager {
            by_time: VecDeque::new(),
            id_to_entry: HashMap::new(),
            hash_to_entry: HashMap::new(),
            highest_id: history.highest_id,
        };

        for store_entry in history.entries {
            let b: Rc<Entry> = Rc::new(store_entry);
            manager.by_time.push_back(b.clone());
            manager.id_to_entry.insert(b.id, b.clone());
            manager.hash_to_entry.insert(b.hash(), b.clone());
        }

        (manager, created)
    }

    pub fn list_history(&self) -> VecDeque<Rc<Entry>> {
        return self.by_time.clone(); // see if .iter() can avoid clone
    }

    pub fn retrieve(&self, id: u32) -> Option<&Entry> {
        self.id_to_entry.get(&id).map(|entry| entry.deref())
    }

    pub fn notify(&mut self, mut entry: Entry) -> Rc<Entry> {
        let hash = entry.hash();
        if let Some(existing) = self.hash_to_entry.get(&hash) {
            // Handle duplicate entry case

            // unfortunately this is O(n)
            // theoretically, a linked list will make random removals O(1), but:
            // - such a linked list requires custom type with unsafe code
            // - it can be slower because of poor cache locality (consider benchmarking)
            // consider using a tombstone flag to mark deleted entries
            if let Some(pos) = self.by_time.iter().position(|x| x.hash() == hash) {
                self.by_time.remove(pos); // O(n) worst case because of shifting elements
            }

            entry.id = existing.id;
        } else {
            self.highest_id += 1;
            entry.id = self.highest_id;
        }

        let id = entry.id;
        let entry = Rc::new(entry);

        self.id_to_entry.insert(id, entry.clone());
        self.hash_to_entry.insert(hash, entry.clone());
        self.by_time.push_front(entry.clone());

        self.save().unwrap();

        entry
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut history = History {
            entries: Vec::new(),
            highest_id: self.highest_id,
        };

        for entry in &self.by_time {
            let entry2 = Entry {
                id: entry.id,
                timestamp: entry.timestamp,
                contents: entry.contents.clone(),
            };
            history.entries.push(entry2);
        }

        let _ = store::save(history);
        Ok(())
    }
}

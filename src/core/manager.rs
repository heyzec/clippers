use crate::core::entry::Entry;
use crate::core::store::{self, History};
use std::ops::Deref;
use std::{
    collections::{HashMap, VecDeque},
    rc::Rc,
};

pub struct Manager {
    by_time: VecDeque<Rc<Entry>>,
    id_to_entry: HashMap<u32, Rc<Entry>>,
    highest_id: u32,
}

impl Manager {
    pub fn get_manager() -> (Self, bool) {
        let (history, created) = store::load().unwrap();

        let mut manager = Manager {
            by_time: VecDeque::new(),
            id_to_entry: HashMap::new(),
            highest_id: history.highest_id,
        };

        for store_entry in history.entries {
            let b: Rc<Entry> = Rc::new(store_entry);
            manager.by_time.push_back(b.clone());
            manager.id_to_entry.insert(b.id, b.clone());
        }

        (manager, created)
    }

    pub fn list_history(&self) -> VecDeque<Rc<Entry>> {
        return self.by_time.clone(); // see if .iter() can avoid clone
    }

    pub fn retrieve(&self, id: u32) -> Option<&Entry> {
        self.id_to_entry.get(&id).map(|entry| entry.deref())
    }

    pub fn notify(&mut self, mut entry: Entry) -> () {
        self.highest_id += 1;
        let id = self.highest_id;
        entry.id = id;

        let entry = Rc::new(entry);
        self.id_to_entry.insert(id, entry.clone());
        self.by_time.push_front(entry);

        self.save().unwrap();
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

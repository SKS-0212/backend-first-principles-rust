use super::Snippet;
use std::collections::HashMap;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Default)]
struct Store {
    snippets: HashMap<u64, Snippet>,
    next_id: u64,
}

#[derive(Default)]
pub struct MemoryRepo {
    store: RwLock<Store>,
}

impl MemoryRepo {
    pub fn create(&self, title: String, language: String, code: String) -> Snippet {
        let mut store: RwLockWriteGuard<Store> = self.store.write().unwrap();
        store.next_id += 1;
        let snippet: Snippet = Snippet {
            id: store.next_id,
            title,
            language,
            code,
        };
        store.snippets.insert(snippet.id, snippet.clone());
        snippet
    }

    pub fn get(&self, id: u64) -> Option<Snippet> {
        let store: RwLockReadGuard<Store> = self.store.read().unwrap();
        store.snippets.get(&id).cloned()
    }

    pub fn list(&self) -> Vec<Snippet> {
        let store: RwLockReadGuard<Store> = self.store.read().unwrap();
        let mut list: Vec<Snippet> = store.snippets.values().cloned().collect();
        list.sort_by_key(|snippet: &Snippet| snippet.id);
        list
    }

    pub fn update(
        &self,
        id: u64,
        title: String,
        language: String,
        code: String,
    ) -> Option<Snippet> {
        let mut store: RwLockWriteGuard<Store> = self.store.write().unwrap();
        let snippet: &mut Snippet = store.snippets.get_mut(&id)?;
        snippet.title = title;
        snippet.language = language;
        snippet.code = code;
        Some(snippet.clone())
    }

    pub fn delete(&self, id: u64) -> bool {
        let mut store: RwLockWriteGuard<Store> = self.store.write().unwrap();
        store.snippets.remove(&id).is_some()
    }
}

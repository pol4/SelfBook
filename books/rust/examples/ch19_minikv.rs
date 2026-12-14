//! Глава 19. Итоговый проект `minikv`: мини-хранилище ключ–значение.
//!
//! Запуск:       cargo run --example ch19_minikv
//! Тесты:        cargo test --example ch19_minikv
//! Проверки:     cargo clippy --example ch19_minikv ; cargo audit

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug)]
pub enum KvError {
    Io(std::io::Error),
    Poisoned,
}

impl std::fmt::Display for KvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KvError::Io(e) => write!(f, "ошибка ввода-вывода: {e}"),
            KvError::Poisoned => write!(f, "мьютекс отравлен (panic в другом потоке)"),
        }
    }
}
impl std::error::Error for KvError {}
impl From<std::io::Error> for KvError {
    fn from(e: std::io::Error) -> Self {
        KvError::Io(e)
    }
}

pub struct Store {
    data: Mutex<HashMap<String, String>>,
    path: Option<std::path::PathBuf>,
}

impl Store {
    pub fn new() -> Self {
        Store { data: Mutex::new(HashMap::new()), path: None }
    }

    pub fn with_path(path: std::path::PathBuf) -> Self {
        Store { data: Mutex::new(HashMap::new()), path: Some(path) }
    }

    pub fn put(&self, key: String, value: String) -> Result<(), KvError> {
        let mut map = self.data.lock().map_err(|_| KvError::Poisoned)?;
        map.insert(key, value);
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let map = self.data.lock().ok()?;
        map.get(key).cloned()
    }

    pub fn save(&self) -> Result<(), KvError> {
        if let Some(path) = &self.path {
            let map = self.data.lock().map_err(|_| KvError::Poisoned)?;
            let mut out = String::new();
            for (k, v) in map.iter() {
                out.push_str(k);
                out.push('\t');
                out.push_str(v);
                out.push('\n');
            }
            std::fs::write(path, out)?;
        }
        Ok(())
    }
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}

/// Многопоточная запись: разделение владения через Arc, без гонок (Send/Sync).
pub fn concurrent_put(store: Arc<Store>, n: usize) {
    let mut handles = vec![];
    for i in 0..n {
        let s = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            s.put(format!("key{i}"), format!("val{i}")).unwrap();
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
}

fn main() {
    let store = Arc::new(Store::new());
    store.put("hello".into(), "world".into()).unwrap();
    println!("get(hello) = {:?}", store.get("hello"));
    println!("get(missing) = {:?}", store.get("missing"));

    concurrent_put(Arc::clone(&store), 100);
    println!("после 100 параллельных put: get(key99) = {:?}", store.get("key99"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_roundtrip() {
        let s = Store::new();
        s.put("a".into(), "1".into()).unwrap();
        assert_eq!(s.get("a"), Some("1".to_string()));
        assert_eq!(s.get("missing"), None);
    }

    #[test]
    fn concurrent_writes() {
        let store = Arc::new(Store::new());
        concurrent_put(Arc::clone(&store), 50);
        for i in 0..50 {
            assert_eq!(store.get(&format!("key{i}")), Some(format!("val{i}")));
        }
    }
}

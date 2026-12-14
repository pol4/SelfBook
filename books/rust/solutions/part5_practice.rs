//! Practicum, Part V — solutions: engineering and delivery.
//!
//! Run: cargo run --example sol_part5_practice
//!
//! Task 1. Extending minikv: an append-only log (WAL) + recovery.
//! Task 2. CI: configuration as data (printed; put it in .github/workflows).
//! Task 3. Profiling: methodology and what to look for.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::sync::Mutex;

// ===========================================================================
// Task 1. A KV store with a log: every change is appended to the WAL,
//     and at startup the log is replayed (recovery).
// ===========================================================================
pub struct WalStore {
    mem: Mutex<HashMap<String, Option<String>>>,
    wal: Mutex<File>,
}

impl WalStore {
    /// Opens (or creates) the log and restores the state.
    pub fn open(path: &str) -> std::io::Result<Self> {
        let mut mem: HashMap<String, Option<String>> = HashMap::new();
        // Recovery: replay the log.
        if let Ok(f) = File::open(path) {
            for line in BufReader::new(f).lines() {
                let line = line?;
                if let Some((k, v)) = parse_record(&line) {
                    mem.insert(k, v);
                }
            }
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(WalStore { mem: Mutex::new(mem), wal: Mutex::new(file) })
    }

    pub fn put(&self, key: &str, value: &str) -> std::io::Result<()> {
        let record = format!("S\t{key}\t{value}\n"); // S = Set
        self.wal.lock().unwrap().write_all(record.as_bytes())?; // durable
        self.mem.lock().unwrap().insert(key.into(), Some(value.into()));
        Ok(())
    }

    pub fn delete(&self, key: &str) -> std::io::Result<()> {
        let record = format!("D\t{key}\n"); // D = Delete
        self.wal.lock().unwrap().write_all(record.as_bytes())?;
        self.mem.lock().unwrap().insert(key.into(), None);
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.mem.lock().unwrap().get(key).cloned().flatten()
    }
}

fn parse_record(line: &str) -> Option<(String, Option<String>)> {
    let mut it = line.splitn(3, '\t');
    match it.next()? {
        "S" => {
            let k = it.next()?.to_string();
            let v = it.next()?.to_string();
            Some((k, Some(v)))
        }
        "D" => Some((it.next()?.to_string(), None)),
        _ => None,
    }
}

// ===========================================================================
// Task 2. CI as code: we print a ready-made workflow (put it in .github/workflows/ci.yml).
// ===========================================================================
fn ci_workflow() -> &'static str {
    "\
name: CI
on: [push, pull_request]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo fmt --all -- --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test --all
      - run: cargo install cargo-audit && cargo audit
"
}

fn main() -> std::io::Result<()> {
    println!("== З1. minikv с журналом (WAL) ==");
    let path = "/tmp/minikv_wal.log";
    let _ = std::fs::remove_file(path);

    {
        let db = WalStore::open(path)?;
        db.put("user", "alice")?;
        db.put("role", "admin")?;
        db.delete("role")?; // roll back the role
        db.put("user", "bob")?; // overwrite
    } // the file is closed, but the data is already on disk

    // "Restart": open again — the log is replayed.
    let db = WalStore::open(path)?;
    println!("  после recovery: user = {:?}", db.get("user"));
    println!("  после recovery: role = {:?} (был удалён)", db.get("role"));

    println!("\n== З2. CI-конфигурация ==");
    println!("{}", ci_workflow());

    println!("== З3. Профилирование ==");
    println!("  Порядок действий:");
    println!("   1) измерьте (criterion / perf / flamegraph), НЕ угадывайте;");
    println!("   2) типичное узкое место minikv: аллокации String на вставку и");
    println!("      клонирование при чтении, а не мьютекс при равномерной нагрузке;");
    println!("   3) кандидаты: Arc<str>/интернирование, шардирование RwLock,");
    println!("      буферизация записи в журнал;");
    println!("   4) после каждой правки — новый замер: оптимизация без измерения = регрессия.");
    Ok(())
}

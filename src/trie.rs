use rocksdb::{DB, Options};
use sha3::{Digest, Keccak256};
use std::sync::Arc;

pub struct QuantumTrieStorage {
    db: Arc<DB>,
}

impl QuantumTrieStorage {
    pub fn new(path: &str) -> Self {
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.set_max_background_jobs(4);
        let db = DB::open(&opts, path).unwrap();
        Self { db: Arc::new(db) }
    }

    pub fn put_state_node(&self, key: &[u8], value: &[u8]) -> Result<(), String> {
        let mut hasher = Keccak256::new();
        hasher.update(value);
        let _hash = hasher.finalize();

        self.db.put(key, value).map_err(|e| e.to_string())
    }

    pub fn get_state_node(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.db.get(key).unwrap_or(None)
    }
}

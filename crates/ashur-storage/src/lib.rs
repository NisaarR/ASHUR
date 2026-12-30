use ashur_primitives::{Account, Address, State};
use rocksdb::{Options, WriteBatch, DB};
use std::path::Path;

const SCHEMA_VERSION: u32 = 1;
const STATE_ROOT_KEY: &[u8] = b"meta:state-root";
const SCHEMA_KEY: &[u8] = b"meta:schema";
const TREASURY_KEY: &[u8] = b"meta:treasury";
const ACCOUNT_PREFIX: &[u8] = b"account:";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageError {
    Open(String),
    UnsupportedSchema(u32),
    MissingTreasury,
    InvalidAccountEncoding,
    InvalidRoot,
    Commit(String),
}

pub struct RocksStateStore {
    db: DB,
}

impl RocksStateStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let mut options = Options::default();
        options.create_if_missing(true);
        options.set_max_open_files(64);
        let db = DB::open(&options, path).map_err(|error| StorageError::Open(error.to_string()))?;
        Ok(Self { db })
    }

    pub fn initialize_schema(&self) -> Result<(), StorageError> {
        if let Some(raw) = self
            .db
            .get(SCHEMA_KEY)
            .map_err(|error| StorageError::Open(error.to_string()))?
        {
            let version = decode_u32(&raw).ok_or(StorageError::InvalidAccountEncoding)?;
            if version != SCHEMA_VERSION {
                return Err(StorageError::UnsupportedSchema(version));
            }
        } else {
            let mut batch = WriteBatch::default();
            batch.put(SCHEMA_KEY, SCHEMA_VERSION.to_be_bytes());
            self.db
                .write(batch)
                .map_err(|error| StorageError::Commit(error.to_string()))?;
        }
        Ok(())
    }

    pub fn save_state(&mut self, state: &State) -> Result<[u8; 32], StorageError> {
        self.initialize_schema()?;
        let root = state.state_root();
        let mut batch = WriteBatch::default();

        let treasury = state.treasury();
        batch.put(TREASURY_KEY, treasury.to_bytes());

        let prefix = ACCOUNT_PREFIX;
        let existing_keys: Vec<Vec<u8>> = self
            .db
            .iterator(rocksdb::IteratorMode::Start)
            .filter_map(|item| item.ok())
            .map(|(key, _)| key.to_vec())
            .filter(|key| key.starts_with(prefix))
            .collect();
        for key in existing_keys {
            batch.delete(key);
        }

        for (address, account) in state.account_entries() {
            let mut key = Vec::with_capacity(prefix.len() + 32);
            key.extend_from_slice(prefix);
            key.extend_from_slice(&address.to_bytes());
            batch.put(key, encode_account(account));
        }
        batch.put(STATE_ROOT_KEY, root);
        self.db
            .write(batch)
            .map_err(|error| StorageError::Commit(error.to_string()))?;
        Ok(root)
    }

    pub fn load_state(&mut self) -> Result<State, StorageError> {
        self.initialize_schema()?;
        let treasury_raw = self
            .db
            .get(TREASURY_KEY)
            .map_err(|error| StorageError::Open(error.to_string()))?
            .ok_or(StorageError::MissingTreasury)?;
        let treasury_bytes: [u8; 32] = treasury_raw
            .as_slice()
            .try_into()
            .map_err(|_| StorageError::InvalidAccountEncoding)?;
        let treasury = Address::from_bytes(treasury_bytes);

        let mut entries = Vec::new();
        for item in self.db.iterator(rocksdb::IteratorMode::Start) {
            let (key, value) = item.map_err(|error| StorageError::Open(error.to_string()))?;
            if !key.starts_with(ACCOUNT_PREFIX) {
                continue;
            }
            if key.len() != ACCOUNT_PREFIX.len() + 32 {
                return Err(StorageError::InvalidAccountEncoding);
            }
            let address_bytes: [u8; 32] = key[ACCOUNT_PREFIX.len()..]
                .try_into()
                .map_err(|_| StorageError::InvalidAccountEncoding)?;
            let account = decode_account(&value).ok_or(StorageError::InvalidAccountEncoding)?;
            entries.push((Address::from_bytes(address_bytes), account));
        }
        if entries.is_empty() {
            return Err(StorageError::MissingTreasury);
        }

        let state =
            State::restore(treasury, &entries).map_err(|_| StorageError::MissingTreasury)?;
        let persisted_root = self
            .db
            .get(STATE_ROOT_KEY)
            .map_err(|error| StorageError::Open(error.to_string()))?
            .ok_or(StorageError::InvalidRoot)?;
        let persisted_root: [u8; 32] = persisted_root
            .as_slice()
            .try_into()
            .map_err(|_| StorageError::InvalidRoot)?;
        if persisted_root != state.state_root() {
            return Err(StorageError::InvalidRoot);
        }
        Ok(state)
    }
}

fn encode_account(account: Account) -> [u8; 24] {
    let mut encoded = [0u8; 24];
    encoded[0..16].copy_from_slice(&account.balance.to_be_bytes());
    encoded[16..24].copy_from_slice(&account.nonce.to_be_bytes());
    encoded
}

fn decode_account(encoded: &[u8]) -> Option<Account> {
    if encoded.len() != 24 {
        return None;
    }
    let balance = u128::from_be_bytes(encoded[0..16].try_into().ok()?);
    let nonce = u64::from_be_bytes(encoded[16..24].try_into().ok()?);
    Some(Account { balance, nonce })
}

fn decode_u32(encoded: &[u8]) -> Option<u32> {
    let bytes: [u8; 4] = encoded.try_into().ok()?;
    Some(u32::from_be_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ashur_primitives::Address;

    fn address(seed: u8) -> Address {
        Address::from_bytes([seed; 32])
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("ashur-{name}-{}", std::process::id()))
    }

    #[test]
    fn state_round_trip_preserves_accounts_and_root() {
        let path = temp_path("round-trip");
        let _ = std::fs::remove_dir_all(&path);
        let treasury = address(99);
        let sender = address(1);
        let recipient = address(2);
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();

        let mut store = RocksStateStore::open(&path).unwrap();
        let before_root = store.save_state(&state).unwrap();
        drop(store);

        let mut reopened = RocksStateStore::open(&path).unwrap();
        let restored = reopened.load_state().unwrap();
        assert_eq!(restored.state_root(), before_root);
        assert_eq!(restored.account(&sender), state.account(&sender));
        assert_eq!(restored.account(&recipient), state.account(&recipient));
        assert_eq!(restored.treasury(), treasury);

        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    fn persisted_root_mismatch_is_rejected() {
        let path = temp_path("root-mismatch");
        let _ = std::fs::remove_dir_all(&path);
        let treasury = address(99);
        let state = State::new(treasury);

        let mut store = RocksStateStore::open(&path).unwrap();
        store.save_state(&state).unwrap();
        store.db.put(STATE_ROOT_KEY, [0u8; 32]).unwrap();

        assert!(matches!(store.load_state(), Err(StorageError::InvalidRoot)));
        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    fn unknown_schema_version_is_rejected() {
        let path = temp_path("unknown-schema");
        let _ = std::fs::remove_dir_all(&path);
        let store = RocksStateStore::open(&path).unwrap();
        store.db.put(SCHEMA_KEY, 999u32.to_be_bytes()).unwrap();

        assert_eq!(
            store.initialize_schema(),
            Err(StorageError::UnsupportedSchema(999))
        );
        let _ = std::fs::remove_dir_all(&path);
    }
}

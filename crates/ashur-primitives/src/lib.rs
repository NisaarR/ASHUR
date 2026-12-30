use ed25519_dalek::{Signature, Signer, VerifyingKey};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::collections::HashMap;

pub use ed25519_dalek::SigningKey;
pub const SIGNATURE_DOMAIN: &[u8] = b"ASHUR/SIGNATURE/V1\0";
pub const ADDRESS_DOMAIN: &[u8] = b"ASHUR/ADDRESS/V1\0";
pub const TRANSACTION_ID_DOMAIN: &[u8] = b"ASHUR/TRANSACTION_ID/V1\0";
pub const STATE_EMPTY_DOMAIN: &[u8] = b"ASHUR/STATE/EMPTY/V1\0";
pub const STATE_LEAF_DOMAIN: &[u8] = b"ASHUR/STATE/LEAF/V1\0";
pub const STATE_INTERNAL_DOMAIN: &[u8] = b"ASHUR/STATE/INTERNAL/V1\0";

pub const CANONICAL_TRANSACTION_LENGTH: usize = 210;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Address(pub [u8; 32]);

impl Ord for Address {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Address {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Address {
    pub fn from_public_key(public_key: &VerifyingKey) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(ADDRESS_DOMAIN);
        hasher.update(public_key.to_bytes());
        Self(hasher.finalize().into())
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn to_bytes(self) -> [u8; 32] {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Account {
    pub balance: u128,
    pub nonce: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsignedTransaction {
    pub version: u16,
    pub chain_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub amount: u128,
    pub fee: u128,
    pub nonce: u64,
}

impl UnsignedTransaction {
    pub fn new(
        version: u16,
        chain_id: u64,
        sender: Address,
        recipient: Address,
        amount: u128,
        fee: u128,
        nonce: u64,
    ) -> Self {
        Self {
            version,
            chain_id,
            sender,
            recipient,
            amount,
            fee,
            nonce,
        }
    }

    pub fn signing_payload(&self) -> Result<[u8; 133], PayloadError> {
        if self.version != 1 {
            return Err(PayloadError::UnsupportedVersion);
        }

        let mut payload = [0u8; 133];
        payload[0..SIGNATURE_DOMAIN.len()].copy_from_slice(SIGNATURE_DOMAIN);
        payload[19..21].copy_from_slice(&self.version.to_be_bytes());
        payload[21..29].copy_from_slice(&self.chain_id.to_be_bytes());
        payload[29..61].copy_from_slice(&self.sender.to_bytes());
        payload[61..93].copy_from_slice(&self.recipient.to_bytes());
        payload[93..109].copy_from_slice(&self.amount.to_be_bytes());
        payload[109..125].copy_from_slice(&self.fee.to_be_bytes());
        payload[125..133].copy_from_slice(&self.nonce.to_be_bytes());
        Ok(payload)
    }

    pub fn from_transaction(transaction: &Transaction) -> Self {
        Self {
            version: transaction.version,
            chain_id: transaction.chain_id,
            sender: transaction.sender,
            recipient: transaction.recipient,
            amount: transaction.amount,
            fee: transaction.fee,
            nonce: transaction.nonce,
        }
    }
}

impl From<&Transaction> for UnsignedTransaction {
    fn from(transaction: &Transaction) -> Self {
        Self::from_transaction(transaction)
    }
}

impl From<Transaction> for UnsignedTransaction {
    fn from(transaction: Transaction) -> Self {
        Self::from_transaction(&transaction)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transaction {
    pub version: u16,
    pub chain_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub amount: u128,
    pub fee: u128,
    pub nonce: u64,
    pub public_key: [u8; 32],
    pub signature: [u8; 64],
}

impl Transaction {
    pub fn unsigned(&self) -> UnsignedTransaction {
        UnsignedTransaction::from_transaction(self)
    }

    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(SIGNATURE_DOMAIN.len() + 96);
        bytes.extend_from_slice(SIGNATURE_DOMAIN);
        bytes.extend_from_slice(&self.version.to_be_bytes());
        bytes.extend_from_slice(&self.chain_id.to_be_bytes());
        bytes.extend_from_slice(&self.sender.to_bytes());
        bytes.extend_from_slice(&self.recipient.to_bytes());
        bytes.extend_from_slice(&self.amount.to_be_bytes());
        bytes.extend_from_slice(&self.fee.to_be_bytes());
        bytes.extend_from_slice(&self.nonce.to_be_bytes());
        bytes
    }

    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, EncodingError> {
        if self.version != 1 {
            return Err(EncodingError::UnsupportedVersion);
        }
        VerifyingKey::from_bytes(&self.public_key).map_err(|_| EncodingError::InvalidPublicKey)?;

        let mut bytes = Vec::with_capacity(CANONICAL_TRANSACTION_LENGTH);
        bytes.extend_from_slice(&self.version.to_be_bytes());
        bytes.extend_from_slice(&self.chain_id.to_be_bytes());
        bytes.extend_from_slice(&self.sender.to_bytes());
        bytes.extend_from_slice(&self.recipient.to_bytes());
        bytes.extend_from_slice(&self.amount.to_be_bytes());
        bytes.extend_from_slice(&self.fee.to_be_bytes());
        bytes.extend_from_slice(&self.nonce.to_be_bytes());
        bytes.extend_from_slice(&self.public_key);
        bytes.extend_from_slice(&self.signature);
        Ok(bytes)
    }

    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, EncodingError> {
        if bytes.len() < CANONICAL_TRANSACTION_LENGTH {
            return Err(EncodingError::Truncated {
                actual: bytes.len(),
                expected: CANONICAL_TRANSACTION_LENGTH,
            });
        }
        if bytes.len() > CANONICAL_TRANSACTION_LENGTH {
            return Err(EncodingError::Oversized {
                actual: bytes.len(),
                expected: CANONICAL_TRANSACTION_LENGTH,
            });
        }

        let version =
            u16::from_be_bytes(
                bytes[0..2]
                    .try_into()
                    .map_err(|_| EncodingError::Truncated {
                        actual: bytes.len(),
                        expected: CANONICAL_TRANSACTION_LENGTH,
                    })?,
            );
        if version != 1 {
            return Err(EncodingError::UnsupportedVersion);
        }

        let chain_id =
            u64::from_be_bytes(
                bytes[2..10]
                    .try_into()
                    .map_err(|_| EncodingError::Truncated {
                        actual: bytes.len(),
                        expected: CANONICAL_TRANSACTION_LENGTH,
                    })?,
            );
        let sender = Address::from_bytes(bytes[10..42].try_into().map_err(|_| {
            EncodingError::Truncated {
                actual: bytes.len(),
                expected: CANONICAL_TRANSACTION_LENGTH,
            }
        })?);
        let recipient = Address::from_bytes(bytes[42..74].try_into().map_err(|_| {
            EncodingError::Truncated {
                actual: bytes.len(),
                expected: CANONICAL_TRANSACTION_LENGTH,
            }
        })?);
        let amount = u128::from_be_bytes(bytes[74..90].try_into().map_err(|_| {
            EncodingError::Truncated {
                actual: bytes.len(),
                expected: CANONICAL_TRANSACTION_LENGTH,
            }
        })?);
        let fee = u128::from_be_bytes(bytes[90..106].try_into().map_err(|_| {
            EncodingError::Truncated {
                actual: bytes.len(),
                expected: CANONICAL_TRANSACTION_LENGTH,
            }
        })?);
        let nonce = u64::from_be_bytes(bytes[106..114].try_into().map_err(|_| {
            EncodingError::Truncated {
                actual: bytes.len(),
                expected: CANONICAL_TRANSACTION_LENGTH,
            }
        })?);
        let public_key: [u8; 32] =
            bytes[114..146]
                .try_into()
                .map_err(|_| EncodingError::Truncated {
                    actual: bytes.len(),
                    expected: CANONICAL_TRANSACTION_LENGTH,
                })?;
        let signature: [u8; 64] =
            bytes[146..210]
                .try_into()
                .map_err(|_| EncodingError::Truncated {
                    actual: bytes.len(),
                    expected: CANONICAL_TRANSACTION_LENGTH,
                })?;

        VerifyingKey::from_bytes(&public_key).map_err(|_| EncodingError::InvalidPublicKey)?;

        Ok(Self {
            version,
            chain_id,
            sender,
            recipient,
            amount,
            fee,
            nonce,
            public_key,
            signature,
        })
    }

    pub fn transaction_id(&self) -> Result<[u8; 32], EncodingError> {
        let canonical = self.to_canonical_bytes()?;
        let mut hasher = Sha256::new();
        hasher.update(TRANSACTION_ID_DOMAIN);
        hasher.update(canonical);
        Ok(hasher.finalize().into())
    }

    pub fn sign(
        seed: [u8; 32],
        chain_id: u64,
        sender: Address,
        recipient: Address,
        amount: u128,
        fee: u128,
        nonce: u64,
    ) -> Self {
        let signing_key = SigningKey::from_bytes(&seed);
        let verifying_key = signing_key.verifying_key();
        let mut transaction = Self {
            version: 1,
            chain_id,
            sender,
            recipient,
            amount,
            fee,
            nonce,
            public_key: verifying_key.to_bytes(),
            signature: [0; 64],
        };
        transaction.signature = signing_key.sign(&transaction.signing_bytes()).to_bytes();
        transaction
    }

    pub fn verify_signature(&self) -> Result<(), TransitionError> {
        let public_key = VerifyingKey::from_bytes(&self.public_key)
            .map_err(|_| TransitionError::InvalidPublicKey)?;
        if Address::from_public_key(&public_key) != self.sender {
            return Err(TransitionError::SenderPublicKeyMismatch);
        }
        let signature = Signature::from_bytes(&self.signature);
        public_key
            .verify_strict(&self.signing_bytes(), &signature)
            .map_err(|_| TransitionError::InvalidSignature)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TransitionError {
    UnsupportedVersion,
    WrongChain,
    ZeroAmount,
    DuplicateAccount,
    MissingSender,
    MissingRecipient,
    InvalidPublicKey,
    SenderPublicKeyMismatch,
    InvalidSignature,
    WrongNonce { expected: u64, actual: u64 },
    InsufficientFunds,
    BalanceOverflow,
    TreasuryOverflow,
    NonceOverflow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EncodingError {
    Truncated { actual: usize, expected: usize },
    Oversized { actual: usize, expected: usize },
    UnsupportedVersion,
    InvalidPublicKey,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PayloadError {
    UnsupportedVersion,
}

impl std::fmt::Display for PayloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedVersion => write!(f, "unsupported transaction version"),
        }
    }
}

impl std::error::Error for PayloadError {}

pub struct State {
    accounts: HashMap<Address, Account>,
    treasury: Address,
}

impl State {
    pub fn new(treasury: Address) -> Self {
        let mut accounts = HashMap::new();
        accounts.insert(
            treasury,
            Account {
                balance: 0,
                nonce: 0,
            },
        );
        Self { accounts, treasury }
    }

    pub fn treasury(&self) -> Address {
        self.treasury
    }

    pub fn create_account(
        &mut self,
        address: Address,
        balance: u128,
    ) -> Result<(), TransitionError> {
        if self.accounts.contains_key(&address) {
            return Err(TransitionError::DuplicateAccount);
        }
        self.accounts.insert(address, Account { balance, nonce: 0 });
        Ok(())
    }

    pub fn account(&self, address: &Address) -> Option<Account> {
        self.accounts.get(address).copied()
    }

    pub fn account_entries(&self) -> Vec<(Address, Account)> {
        let mut entries: Vec<(Address, Account)> = self
            .accounts
            .iter()
            .map(|(address, account)| (*address, *account))
            .collect();
        entries.sort_by_key(|(address, _)| *address);
        entries
    }

    pub fn restore(
        treasury: Address,
        entries: &[(Address, Account)],
    ) -> Result<Self, TransitionError> {
        let mut accounts = HashMap::new();
        let mut found_treasury = false;
        for (address, account) in entries {
            if accounts.insert(*address, *account).is_some() {
                return Err(TransitionError::DuplicateAccount);
            }
            found_treasury |= *address == treasury;
        }
        if !found_treasury {
            return Err(TransitionError::MissingSender);
        }
        Ok(Self { accounts, treasury })
    }

    pub fn state_root(&self) -> [u8; 32] {
        if self.accounts.is_empty() {
            return empty_state_hash();
        }
        sparse_state_root(&self.accounts)
    }

    pub fn account_proof(&self, address: &Address) -> Option<AccountProof> {
        let account = self.accounts.get(address).copied()?;
        let mut addresses: Vec<Address> = self.accounts.keys().copied().collect();
        addresses.sort();
        let mut subset = addresses;
        let mut siblings = Vec::with_capacity(256);

        for depth in 0..256 {
            let (zero, one): (Vec<Address>, Vec<Address>) = subset
                .iter()
                .copied()
                .partition(|item| !address_bit(item, depth));
            let target_is_one = address_bit(address, depth);
            let (target, sibling) = if target_is_one {
                (one, zero)
            } else {
                (zero, one)
            };
            siblings.push((
                sparse_subtree_root(&self.accounts, &sibling, depth + 1),
                if target_is_one {
                    ProofSide::Left
                } else {
                    ProofSide::Right
                },
            ));
            subset = target;
        }

        Some(AccountProof {
            address: *address,
            account,
            siblings,
        })
    }

    pub fn apply(
        &mut self,
        transaction: &Transaction,
        chain_id: u64,
    ) -> Result<Receipt, TransitionError> {
        if transaction.version != 1 {
            return Err(TransitionError::UnsupportedVersion);
        }
        if transaction.chain_id != chain_id {
            return Err(TransitionError::WrongChain);
        }
        if transaction.amount == 0 {
            return Err(TransitionError::ZeroAmount);
        }
        transaction.verify_signature()?;

        let sender = self
            .accounts
            .get(&transaction.sender)
            .copied()
            .ok_or(TransitionError::MissingSender)?;
        if !self.accounts.contains_key(&transaction.recipient) {
            return Err(TransitionError::MissingRecipient);
        }
        if transaction.nonce != sender.nonce {
            return Err(TransitionError::WrongNonce {
                expected: sender.nonce,
                actual: transaction.nonce,
            });
        }

        let mut sender_balance = sender.balance;
        let treasury = self
            .accounts
            .get(&self.treasury)
            .copied()
            .ok_or(TransitionError::TreasuryOverflow)?;
        let mut treasury_balance = treasury.balance;

        let mut recipient_balance = 0;
        if transaction.sender == transaction.recipient {
            if sender.balance < transaction.fee {
                return Err(TransitionError::InsufficientFunds);
            }
            sender_balance = sender_balance
                .checked_sub(transaction.fee)
                .ok_or(TransitionError::InsufficientFunds)?;
            if transaction.sender != self.treasury {
                treasury_balance = treasury_balance
                    .checked_add(transaction.fee)
                    .ok_or(TransitionError::TreasuryOverflow)?;
            } else {
                sender_balance = sender_balance
                    .checked_add(transaction.fee)
                    .ok_or(TransitionError::TreasuryOverflow)?;
            }
        } else {
            let required = transaction
                .amount
                .checked_add(transaction.fee)
                .ok_or(TransitionError::InsufficientFunds)?;
            if sender.balance < required {
                return Err(TransitionError::InsufficientFunds);
            }
            sender_balance = sender_balance
                .checked_sub(required)
                .ok_or(TransitionError::InsufficientFunds)?;
            let recipient = self
                .accounts
                .get(&transaction.recipient)
                .copied()
                .ok_or(TransitionError::MissingRecipient)?;
            recipient_balance = recipient
                .balance
                .checked_add(transaction.amount)
                .ok_or(TransitionError::BalanceOverflow)?;
            if transaction.sender == self.treasury {
                sender_balance = sender_balance
                    .checked_add(transaction.fee)
                    .ok_or(TransitionError::TreasuryOverflow)?;
            } else {
                treasury_balance = treasury_balance
                    .checked_add(transaction.fee)
                    .ok_or(TransitionError::TreasuryOverflow)?;
            }
            if transaction.recipient == self.treasury {
                recipient_balance = recipient_balance
                    .checked_add(transaction.fee)
                    .ok_or(TransitionError::TreasuryOverflow)?;
            }
        }

        let next_nonce = sender
            .nonce
            .checked_add(1)
            .ok_or(TransitionError::NonceOverflow)?;

        let sender_account = Account {
            balance: sender_balance,
            nonce: next_nonce,
        };
        self.accounts.insert(transaction.sender, sender_account);

        if transaction.sender != transaction.recipient {
            let recipient = self
                .accounts
                .get(&transaction.recipient)
                .copied()
                .ok_or(TransitionError::MissingRecipient)?;
            self.accounts.insert(
                transaction.recipient,
                Account {
                    balance: recipient_balance,
                    nonce: recipient.nonce,
                },
            );
        }

        if self.treasury != transaction.sender && self.treasury != transaction.recipient {
            self.accounts.insert(
                self.treasury,
                Account {
                    balance: treasury_balance,
                    nonce: treasury.nonce,
                },
            );
        }

        Ok(Receipt {
            transaction_nonce: transaction.nonce,
            sender: transaction.sender,
            recipient: transaction.recipient,
            amount: transaction.amount,
            fee: transaction.fee,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub transaction_nonce: u64,
    pub sender: Address,
    pub recipient: Address,
    pub amount: u128,
    pub fee: u128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProofSide {
    Left,
    Right,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountProof {
    pub address: Address,
    pub account: Account,
    pub siblings: Vec<([u8; 32], ProofSide)>,
}

pub fn empty_state_hash() -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(STATE_EMPTY_DOMAIN);
    hasher.finalize().into()
}

fn address_bit(address: &Address, depth: usize) -> bool {
    if depth >= 256 {
        return false;
    }
    let byte = depth / 8;
    let bit = 7 - (depth % 8);
    (address.0[byte] & (1 << bit)) != 0
}

fn sparse_subtree_root(
    accounts: &HashMap<Address, Account>,
    addresses: &[Address],
    depth: usize,
) -> [u8; 32] {
    if addresses.is_empty() {
        return empty_state_hash();
    }
    if depth == 256 {
        if addresses.len() != 1 {
            return empty_state_hash();
        }
        let address = addresses[0];
        let account = accounts.get(&address).copied().unwrap_or(Account {
            balance: 0,
            nonce: 0,
        });
        return account_leaf_hash(&address, &account);
    }

    let mut zero = Vec::new();
    let mut one = Vec::new();
    for address in addresses {
        if address_bit(address, depth) {
            one.push(*address);
        } else {
            zero.push(*address);
        }
    }
    let left = sparse_subtree_root(accounts, &zero, depth + 1);
    let right = sparse_subtree_root(accounts, &one, depth + 1);
    internal_hash(&left, &right)
}

fn sparse_state_root(accounts: &HashMap<Address, Account>) -> [u8; 32] {
    let addresses: Vec<Address> = accounts.keys().copied().collect();
    sparse_subtree_root(accounts, &addresses, 0)
}

pub fn account_leaf_hash(address: &Address, account: &Account) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(STATE_LEAF_DOMAIN);
    hasher.update(address.to_bytes());
    hasher.update(account.balance.to_be_bytes());
    hasher.update(account.nonce.to_be_bytes());
    hasher.finalize().into()
}

pub fn internal_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(STATE_INTERNAL_DOMAIN);
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

impl AccountProof {
    pub fn verify(&self, expected_root: &[u8; 32]) -> bool {
        let mut current = account_leaf_hash(&self.address, &self.account);
        for (sibling, side) in self.siblings.iter().rev() {
            current = match side {
                ProofSide::Left => internal_hash(sibling, &current),
                ProofSide::Right => internal_hash(&current, sibling),
            };
        }
        &current == expected_root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(seed: u8) -> SigningKey {
        SigningKey::from_bytes(&[seed; 32])
    }

    fn address(signing_key: &SigningKey) -> Address {
        Address::from_public_key(&signing_key.verifying_key())
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn state_root_is_identical_after_different_insertion_order() {
        let treasury = address(&key(99));
        let first = address(&key(1));
        let second = address(&key(2));
        let mut first_state = State::new(treasury);
        first_state.create_account(first, 100).unwrap();
        first_state.create_account(second, 200).unwrap();

        let mut second_state = State::new(treasury);
        second_state.create_account(second, 200).unwrap();
        second_state.create_account(first, 100).unwrap();

        assert_eq!(first_state.state_root(), second_state.state_root());
    }

    #[test]
    fn account_proof_verifies_and_rejects_another_account() {
        let treasury = address(&key(99));
        let first = address(&key(1));
        let second = address(&key(2));
        let mut state = State::new(treasury);
        state.create_account(first, 100).unwrap();
        state.create_account(second, 200).unwrap();

        let root = state.state_root();
        let proof = state.account_proof(&first).unwrap();
        assert!(proof.verify(&root));

        let mut changed = proof.clone();
        changed.account.balance += 1;
        assert!(!changed.verify(&root));
    }

    #[test]
    fn account_proof_rejects_missing_account() {
        let treasury = address(&key(99));
        let missing = address(&key(1));
        let state = State::new(treasury);
        assert_eq!(state.account_proof(&missing), None);
    }

    #[test]
    fn state_root_changes_after_atomic_transition() {
        let treasury = address(&key(99));
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();
        let before = state.state_root();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);

        state.apply(&tx, 7).unwrap();

        assert_ne!(before, state.state_root());
    }

    #[test]
    fn invalid_transition_does_not_change_state_root() {
        let treasury = address(&key(99));
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();
        let before = state.state_root();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);

        assert_eq!(state.apply(&tx, 8), Err(TransitionError::WrongChain));
        assert_eq!(before, state.state_root());
    }

    #[test]
    fn canonical_encoding_round_trip_and_transaction_id_are_deterministic() {
        let sender_key = key(1);
        let recipient_key = key(2);
        let sender = address(&sender_key);
        let recipient = address(&recipient_key);
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);

        let canonical = tx.to_canonical_bytes().unwrap();
        assert_eq!(canonical.len(), CANONICAL_TRANSACTION_LENGTH);
        assert_eq!(Transaction::from_canonical_bytes(&canonical).unwrap(), tx);
        assert_eq!(tx.transaction_id().unwrap(), tx.transaction_id().unwrap());
    }

    #[test]
    fn canonical_encoding_rejects_truncated_and_oversized_input() {
        let tx = Transaction::sign([1; 32], 7, address(&key(1)), address(&key(2)), 100, 5, 0);
        let canonical = tx.to_canonical_bytes().unwrap();

        assert_eq!(
            Transaction::from_canonical_bytes(&canonical[..209]),
            Err(EncodingError::Truncated {
                actual: 209,
                expected: CANONICAL_TRANSACTION_LENGTH,
            })
        );
        let mut oversized = canonical;
        oversized.push(0);
        assert_eq!(
            Transaction::from_canonical_bytes(&oversized),
            Err(EncodingError::Oversized {
                actual: CANONICAL_TRANSACTION_LENGTH + 1,
                expected: CANONICAL_TRANSACTION_LENGTH,
            })
        );
    }

    #[test]
    fn canonical_encoding_rejects_unknown_version() {
        let tx = Transaction::sign([1; 32], 7, address(&key(1)), address(&key(2)), 100, 5, 0);
        let mut unknown = tx;
        unknown.version = 2;

        assert_eq!(
            unknown.to_canonical_bytes(),
            Err(EncodingError::UnsupportedVersion)
        );

        let mut canonical = tx.to_canonical_bytes().unwrap();
        canonical[0..2].copy_from_slice(&2u16.to_be_bytes());
        assert_eq!(
            Transaction::from_canonical_bytes(&canonical),
            Err(EncodingError::UnsupportedVersion)
        );
    }

    #[test]
    fn fixed_encoding_layout_has_documented_field_sizes() {
        assert_eq!(CANONICAL_TRANSACTION_LENGTH, 210);
        let tx = Transaction::sign([1; 32], 7, address(&key(1)), address(&key(2)), 100, 5, 0);
        let canonical = tx.to_canonical_bytes().unwrap();
        let transaction_id = tx.transaction_id().unwrap();

        assert_eq!(&canonical[0..2], &1u16.to_be_bytes());
        assert_eq!(&canonical[2..10], &7u64.to_be_bytes());
        assert_eq!(&canonical[74..90], &100u128.to_be_bytes());
        assert_eq!(&canonical[90..106], &5u128.to_be_bytes());
        assert_eq!(&canonical[106..114], &0u64.to_be_bytes());
        assert_eq!(&canonical[114..146], &tx.public_key);
        assert_eq!(&canonical[146..210], &tx.signature);
        assert_eq!(
            hex(&canonical),
            "000100000000000000076d6530f44179d26f3132381bf6de6e14996b30b247c05faf05f788f5f6fdbb28ee955105f7cf1139fe50ded76fced39edef223d1f6aa5016711f6fe880eb2fd0000000000000000000000000000000640000000000000000000000000000000500000000000000008a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c2fc9cc224a552323dcdd1dbd4f6db15a817b8c0fcb451ef6c48484f2a26754ca44fbc8329c430d75863d2831e469da7be4770979cd3e9944b2f421fd8440b602"
        );
        assert_eq!(
            hex(&transaction_id),
            "52eb9ba6ed8a924edf655db2db99a033bf3da9f88e58667fc01ee85faa9fbb5e"
        );
    }

    #[test]
    fn unsigned_transaction_fields_are_preserved() {
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let unsigned = UnsignedTransaction::new(1, 7, sender, recipient, 100, 5, 42);

        assert_eq!(unsigned.version, 1);
        assert_eq!(unsigned.chain_id, 7);
        assert_eq!(unsigned.sender, sender);
        assert_eq!(unsigned.recipient, recipient);
        assert_eq!(unsigned.amount, 100);
        assert_eq!(unsigned.fee, 5);
        assert_eq!(unsigned.nonce, 42);
    }

    #[test]
    fn signing_payload_is_exactly_133_bytes_and_has_fixed_layout() {
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let unsigned = UnsignedTransaction::new(1, 7, sender, recipient, 100, 5, 42);
        let payload = unsigned.signing_payload().unwrap();

        assert_eq!(payload.len(), 133);
        assert_eq!(&payload[0..19], SIGNATURE_DOMAIN);
        assert_eq!(&payload[19..21], &1u16.to_be_bytes());
        assert_eq!(&payload[21..29], &7u64.to_be_bytes());
        assert_eq!(&payload[29..61], &sender.to_bytes());
        assert_eq!(&payload[61..93], &recipient.to_bytes());
        assert_eq!(&payload[93..109], &100u128.to_be_bytes());
        assert_eq!(&payload[109..125], &5u128.to_be_bytes());
        assert_eq!(&payload[125..133], &42u64.to_be_bytes());
    }

    #[test]
    fn signing_payload_rejects_unknown_version() {
        let unsigned =
            UnsignedTransaction::new(2, 7, address(&key(1)), address(&key(2)), 100, 5, 0);

        assert_eq!(
            unsigned.signing_payload(),
            Err(PayloadError::UnsupportedVersion)
        );
    }

    #[test]
    fn signing_payload_matches_transaction_signing_bytes() {
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 42);
        let unsigned = UnsignedTransaction::from_transaction(&tx);

        assert_eq!(
            unsigned.signing_payload().unwrap().to_vec(),
            tx.signing_bytes()
        );
    }

    #[test]
    fn unsigned_conversion_does_not_include_signature_or_public_key() {
        let tx = Transaction::sign([1; 32], 7, address(&key(1)), address(&key(2)), 100, 5, 0);
        let unsigned: UnsignedTransaction = (&tx).into();

        assert_eq!(unsigned, tx.unsigned());
        assert_eq!(
            unsigned.signing_payload().unwrap().to_vec(),
            tx.signing_bytes()
        );
    }

    #[test]
    fn signing_payload_field_mutation_changes_exact_payload() {
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let mut unsigned = UnsignedTransaction::new(1, 7, sender, recipient, 100, 5, 0);
        let before = unsigned.signing_payload().unwrap();

        unsigned.amount = 101;
        let after = unsigned.signing_payload().unwrap();

        assert_ne!(before, after);
        assert_eq!(&after[93..109], &101u128.to_be_bytes());
    }

    #[test]
    fn signing_payload_supports_boundary_values() {
        let unsigned = UnsignedTransaction::new(
            1,
            u64::MAX,
            address(&key(1)),
            address(&key(2)),
            u128::MAX,
            u128::MAX,
            u64::MAX,
        );
        let payload = unsigned.signing_payload().unwrap();

        assert_eq!(&payload[21..29], &u64::MAX.to_be_bytes());
        assert_eq!(&payload[93..109], &u128::MAX.to_be_bytes());
        assert_eq!(&payload[109..125], &u128::MAX.to_be_bytes());
        assert_eq!(&payload[125..133], &u64::MAX.to_be_bytes());
    }

    #[test]
    fn signing_payload_is_signed_and_verified_verbatim() {
        let tx = Transaction::sign([1; 32], 7, address(&key(1)), address(&key(2)), 100, 5, 0);

        assert_eq!(
            tx.unsigned().signing_payload().unwrap().to_vec(),
            tx.signing_bytes()
        );
        assert_eq!(tx.verify_signature(), Ok(()));
    }

    #[test]
    fn signing_payload_independent_golden_vector() {
        let unsigned = UnsignedTransaction {
            version: 1,
            chain_id: 7,
            sender: Address([0x11; 32]),
            recipient: Address([0x22; 32]),
            amount: 100,
            fee: 5,
            nonce: 42,
        };
        let payload = unsigned.signing_payload().unwrap();

        assert_eq!(
            hex(&payload),
            "41534855522f5349474e41545552452f56310000010000000000000007111111111111111111111111111111111111111111111111111111111111111122222222222222222222222222222222222222222222222222222222222222220000000000000000000000000000006400000000000000000000000000000005000000000000002a"
        );
    }

    #[test]
    fn duplicate_account_is_rejected() {
        let sender_key = key(1);
        let treasury = address(&key(99));
        let mut state = State::new(treasury);
        let sender = address(&sender_key);

        state.create_account(sender, 100).unwrap();
        assert_eq!(
            state.create_account(sender, 200),
            Err(TransitionError::DuplicateAccount)
        );
        assert_eq!(state.account(&sender).unwrap().balance, 100);
    }

    #[test]
    fn transfer_is_atomic_and_fee_reaches_treasury() {
        let sender_key = key(1);
        let recipient_key = key(2);
        let treasury = address(&key(99));
        let sender = address(&sender_key);
        let recipient = address(&recipient_key);
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);

        let receipt = state.apply(&tx, 7).unwrap();

        assert_eq!(receipt.amount, 100);
        assert_eq!(
            state.account(&sender).unwrap(),
            Account {
                balance: 895,
                nonce: 1
            }
        );
        assert_eq!(
            state.account(&recipient).unwrap(),
            Account {
                balance: 150,
                nonce: 0
            }
        );
        assert_eq!(
            state.account(&treasury).unwrap(),
            Account {
                balance: 5,
                nonce: 0
            }
        );
    }

    #[test]
    fn replayed_transaction_is_rejected() {
        let sender_key = key(1);
        let recipient_key = key(2);
        let treasury = address(&key(99));
        let sender = address(&sender_key);
        let recipient = address(&recipient_key);
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);

        state.apply(&tx, 7).unwrap();
        assert_eq!(
            state.apply(&tx, 7),
            Err(TransitionError::WrongNonce {
                expected: 1,
                actual: 0
            })
        );
    }

    #[test]
    fn wrong_chain_is_rejected_without_mutation() {
        let sender_key = key(1);
        let recipient_key = key(2);
        let treasury = address(&key(99));
        let sender = address(&sender_key);
        let recipient = address(&recipient_key);
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        let before = state.account(&sender);

        assert_eq!(state.apply(&tx, 8), Err(TransitionError::WrongChain));
        assert_eq!(state.account(&sender), before);
    }

    #[test]
    fn invalid_signature_is_rejected_without_mutation() {
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let treasury = address(&key(99));
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();
        let mut tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        tx.amount = 101;

        assert_eq!(state.apply(&tx, 7), Err(TransitionError::InvalidSignature));
        assert_eq!(state.account(&sender).unwrap().balance, 1_000);
        assert_eq!(state.account(&recipient).unwrap().balance, 50);
    }

    #[test]
    fn self_transfer_deducts_fee_only() {
        let sender_key = key(1);
        let treasury = address(&key(99));
        let sender = address(&sender_key);
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, sender, 500, 5, 0);

        state.apply(&tx, 7).unwrap();

        assert_eq!(
            state.account(&sender).unwrap(),
            Account {
                balance: 995,
                nonce: 1
            }
        );
        assert_eq!(
            state.account(&treasury).unwrap(),
            Account {
                balance: 5,
                nonce: 0
            }
        );
    }

    #[test]
    fn zero_amount_is_rejected() {
        let treasury = address(&key(99));
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let mut state = State::new(treasury);
        state.create_account(sender, 100).unwrap();
        state.create_account(recipient, 100).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 0, 0, 0);

        assert_eq!(state.apply(&tx, 7), Err(TransitionError::ZeroAmount));
    }

    #[test]
    fn absent_recipient_is_rejected() {
        let treasury = address(&key(99));
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let mut state = State::new(treasury);
        state.create_account(sender, 100).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 10, 1, 0);

        assert_eq!(state.apply(&tx, 7), Err(TransitionError::MissingRecipient));
        assert_eq!(state.account(&sender).unwrap().balance, 100);
    }

    #[test]
    fn insufficient_funds_is_atomic() {
        let treasury = address(&key(99));
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let mut state = State::new(treasury);
        state.create_account(sender, 100).unwrap();
        state.create_account(recipient, 50).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 1, 0);

        assert_eq!(state.apply(&tx, 7), Err(TransitionError::InsufficientFunds));
        assert_eq!(
            state.account(&sender).unwrap(),
            Account {
                balance: 100,
                nonce: 0
            }
        );
        assert_eq!(
            state.account(&recipient).unwrap(),
            Account {
                balance: 50,
                nonce: 0
            }
        );
        assert_eq!(
            state.account(&treasury).unwrap(),
            Account {
                balance: 0,
                nonce: 0
            }
        );
    }

    #[test]
    fn sender_public_key_mismatch_is_rejected() {
        let treasury = address(&key(99));
        let sender = address(&key(1));
        let recipient = address(&key(2));
        let mut state = State::new(treasury);
        state.create_account(sender, 100).unwrap();
        state.create_account(recipient, 50).unwrap();
        let mismatch_tx = Transaction::sign([2; 32], 7, sender, recipient, 10, 1, 0);
        assert_eq!(
            mismatch_tx.verify_signature(),
            Err(TransitionError::SenderPublicKeyMismatch)
        );
    }

    #[test]
    fn treasury_as_recipient_receives_transfer_and_fee_once() {
        let treasury = address(&key(99));
        let sender = address(&key(1));
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        let tx = Transaction::sign([1; 32], 7, sender, treasury, 100, 5, 0);

        state.apply(&tx, 7).unwrap();

        assert_eq!(
            state.account(&sender).unwrap(),
            Account {
                balance: 895,
                nonce: 1
            }
        );
        assert_eq!(
            state.account(&treasury).unwrap(),
            Account {
                balance: 105,
                nonce: 0
            }
        );
    }

    #[test]
    fn treasury_as_sender_keeps_fee_and_uses_only_transfer_balance() {
        let treasury = address(&key(99));
        let recipient = address(&key(2));
        let mut state = State::new(treasury);
        state.accounts.insert(
            treasury,
            Account {
                balance: 1_000,
                nonce: 0,
            },
        );
        state.create_account(recipient, 50).unwrap();
        let tx = Transaction::sign([99; 32], 7, treasury, recipient, 100, 5, 0);

        state.apply(&tx, 7).unwrap();

        assert_eq!(
            state.account(&treasury).unwrap(),
            Account {
                balance: 900,
                nonce: 1
            }
        );
        assert_eq!(
            state.account(&recipient).unwrap(),
            Account {
                balance: 150,
                nonce: 0
            }
        );
    }
}

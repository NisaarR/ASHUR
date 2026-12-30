use ashur_primitives::{State, Transaction, TransitionError};
use sha2::{Digest, Sha256};

pub const BLOCK_DOMAIN: &[u8] = b"ASHUR/BLOCK/V1\0";
pub const TRANSACTION_LIST_DOMAIN: &[u8] = b"ASHUR/TRANSACTION_LIST/V1\0";
pub const RECEIPT_LIST_DOMAIN: &[u8] = b"ASHUR/RECEIPT_LIST/V1\0";
pub const RECEIPT_LENGTH: usize = 53;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Block {
    pub version: u16,
    pub chain_id: u64,
    pub height: u64,
    pub parent_hash: [u8; 32],
    pub ordered_transaction_commitment: [u8; 32],
    pub receipt_commitment: [u8; 32],
    pub state_root: [u8; 32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub transaction_id: [u8; 32],
    pub success: bool,
    pub fee: u128,
    pub error_code: u32,
}

impl Receipt {
    pub fn to_canonical_bytes(&self) -> [u8; RECEIPT_LENGTH] {
        let mut bytes = [0u8; RECEIPT_LENGTH];
        bytes[0..32].copy_from_slice(&self.transaction_id);
        bytes[32] = u8::from(self.success);
        bytes[33..49].copy_from_slice(&self.fee.to_be_bytes());
        bytes[49..53].copy_from_slice(&self.error_code.to_be_bytes());
        bytes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutionError {
    UnsupportedVersion,
    WrongChain,
    WrongHeight { expected: u64, actual: u64 },
    WrongParent,
    HeightOverflow,
    DuplicateTransaction,
    TransactionEncoding,
    TransactionCommitmentMismatch,
    ReceiptCommitmentMismatch,
    StateRootMismatch,
    StateRestore,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutedBlock {
    pub block: Block,
    pub receipts: Vec<Receipt>,
    pub block_hash: [u8; 32],
}

pub fn error_code(error: &TransitionError) -> u32 {
    match error {
        TransitionError::UnsupportedVersion => 1,
        TransitionError::WrongChain => 2,
        TransitionError::ZeroAmount => 3,
        TransitionError::DuplicateAccount => 4,
        TransitionError::MissingSender => 5,
        TransitionError::MissingRecipient => 6,
        TransitionError::InvalidPublicKey => 7,
        TransitionError::SenderPublicKeyMismatch => 8,
        TransitionError::InvalidSignature => 9,
        TransitionError::WrongNonce { .. } => 10,
        TransitionError::InsufficientFunds => 11,
        TransitionError::BalanceOverflow => 12,
        TransitionError::TreasuryOverflow => 13,
        TransitionError::NonceOverflow => 14,
    }
}

pub fn ordered_transaction_commitment(
    transactions: &[Transaction],
) -> Result<[u8; 32], ExecutionError> {
    let mut hasher = Sha256::new();
    hasher.update(TRANSACTION_LIST_DOMAIN);
    hasher.update(
        u64::try_from(transactions.len())
            .map_err(|_| ExecutionError::TransactionEncoding)?
            .to_be_bytes(),
    );
    for transaction in transactions {
        let canonical = transaction
            .to_canonical_bytes()
            .map_err(|_| ExecutionError::TransactionEncoding)?;
        hasher.update(
            u32::try_from(canonical.len())
                .map_err(|_| ExecutionError::TransactionEncoding)?
                .to_be_bytes(),
        );
        hasher.update(canonical);
    }
    Ok(hasher.finalize().into())
}

pub fn receipt_commitment(receipts: &[Receipt]) -> Result<[u8; 32], ExecutionError> {
    let mut hasher = Sha256::new();
    hasher.update(RECEIPT_LIST_DOMAIN);
    hasher.update(
        u64::try_from(receipts.len())
            .map_err(|_| ExecutionError::TransactionEncoding)?
            .to_be_bytes(),
    );
    for receipt in receipts {
        hasher.update(receipt.to_canonical_bytes());
    }
    Ok(hasher.finalize().into())
}

pub fn block_hash(block: &Block) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(BLOCK_DOMAIN);
    hasher.update(block.version.to_be_bytes());
    hasher.update(block.chain_id.to_be_bytes());
    hasher.update(block.height.to_be_bytes());
    hasher.update(block.parent_hash);
    hasher.update(block.ordered_transaction_commitment);
    hasher.update(block.receipt_commitment);
    hasher.update(block.state_root);
    hasher.finalize().into()
}

pub fn execute_block(
    parent: &State,
    parent_height: u64,
    parent_hash: [u8; 32],
    chain_id: u64,
    block: &Block,
    transactions: &[Transaction],
) -> Result<(State, ExecutedBlock), ExecutionError> {
    if block.version != 1 {
        return Err(ExecutionError::UnsupportedVersion);
    }
    if block.chain_id != chain_id {
        return Err(ExecutionError::WrongChain);
    }
    let expected_height = parent_height
        .checked_add(1)
        .ok_or(ExecutionError::HeightOverflow)?;
    if block.height != expected_height {
        return Err(ExecutionError::WrongHeight {
            expected: expected_height,
            actual: block.height,
        });
    }
    if block.parent_hash != parent_hash {
        return Err(ExecutionError::WrongParent);
    }

    let mut seen = std::collections::HashSet::new();
    for transaction in transactions {
        let transaction_id = transaction
            .transaction_id()
            .map_err(|_| ExecutionError::TransactionEncoding)?;
        if !seen.insert(transaction_id) {
            return Err(ExecutionError::DuplicateTransaction);
        }
    }

    let actual_transaction_commitment = ordered_transaction_commitment(transactions)?;
    if block.ordered_transaction_commitment != actual_transaction_commitment {
        return Err(ExecutionError::TransactionCommitmentMismatch);
    }

    let mut staged = State::restore(parent.treasury(), &parent.account_entries())
        .map_err(|_| ExecutionError::StateRestore)?;
    let mut receipts = Vec::with_capacity(transactions.len());

    for transaction in transactions {
        let transaction_id = transaction
            .transaction_id()
            .map_err(|_| ExecutionError::TransactionEncoding)?;
        match staged.apply(transaction, chain_id) {
            Ok(_receipt) => receipts.push(Receipt {
                transaction_id,
                success: true,
                fee: transaction.fee,
                error_code: 0,
            }),
            Err(error) => receipts.push(Receipt {
                transaction_id,
                success: false,
                fee: transaction.fee,
                error_code: error_code(&error),
            }),
        }
    }

    let actual_receipt_commitment = receipt_commitment(&receipts)?;
    if block.receipt_commitment != actual_receipt_commitment {
        return Err(ExecutionError::ReceiptCommitmentMismatch);
    }
    let actual_state_root = staged.state_root();
    if block.state_root != actual_state_root {
        return Err(ExecutionError::StateRootMismatch);
    }

    let executed_block = ExecutedBlock {
        block: *block,
        receipts,
        block_hash: block_hash(block),
    };
    Ok((staged, executed_block))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ashur_primitives::{Address, SigningKey};

    fn address(seed: u8) -> Address {
        Address::from_public_key(&SigningKey::from_bytes(&[seed; 32]).verifying_key())
    }

    fn build_block(
        parent_height: u64,
        parent_hash: [u8; 32],
        parent: &State,
        transactions: &[Transaction],
    ) -> (State, Block) {
        let mut staged = State::restore(parent.treasury(), &parent.account_entries()).unwrap();
        let mut receipts = Vec::new();
        for transaction in transactions {
            let transaction_id = transaction.transaction_id().unwrap();
            match staged.apply(transaction, 7) {
                Ok(_) => receipts.push(Receipt {
                    transaction_id,
                    success: true,
                    fee: transaction.fee,
                    error_code: 0,
                }),
                Err(error) => receipts.push(Receipt {
                    transaction_id,
                    success: false,
                    fee: transaction.fee,
                    error_code: error_code(&error),
                }),
            }
        }

        let block = Block {
            version: 1,
            chain_id: 7,
            height: parent_height.checked_add(1).unwrap(),
            parent_hash,
            ordered_transaction_commitment: ordered_transaction_commitment(transactions).unwrap(),
            receipt_commitment: receipt_commitment(&receipts).unwrap(),
            state_root: staged.state_root(),
        };
        (staged, block)
    }

    fn setup() -> (State, Address, Address, Address) {
        let treasury = address(99);
        let sender = address(1);
        let recipient = address(2);
        let mut state = State::new(treasury);
        state.create_account(sender, 1_000).unwrap();
        state.create_account(recipient, 50).unwrap();
        (state, treasury, sender, recipient)
    }

    #[test]
    fn valid_block_executes_deterministically() {
        let (parent, _treasury, sender, recipient) = setup();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        let (_, block) = build_block(0, [0u8; 32], &parent, &[tx]);

        let (state, executed) = execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]).unwrap();

        assert_eq!(executed.receipts.len(), 1);
        assert!(executed.receipts[0].success);
        assert_eq!(executed.receipts[0].error_code, 0);
        assert_eq!(state.account(&sender).unwrap().balance, 895);
        assert_eq!(state.account(&recipient).unwrap().balance, 150);
        assert_eq!(block.state_root, state.state_root());
    }

    #[test]
    fn replayed_block_has_identical_commitments() {
        let (parent, _treasury, sender, recipient) = setup();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        let (_, block) = build_block(0, [0u8; 32], &parent, &[tx]);

        let (first, first_executed) =
            execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]).unwrap();
        let (second, second_executed) =
            execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]).unwrap();

        assert_eq!(first.state_root(), second.state_root());
        assert_eq!(first_executed.block_hash, second_executed.block_hash);
        assert_eq!(
            receipt_commitment(&first_executed.receipts).unwrap(),
            block.receipt_commitment
        );
    }

    #[test]
    fn wrong_height_and_parent_are_rejected() {
        let (parent, _treasury, sender, recipient) = setup();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        let (_, mut block) = build_block(0, [0u8; 32], &parent, &[tx]);

        block.height = 3;
        assert!(matches!(
            execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]),
            Err(ExecutionError::WrongHeight {
                expected: 1,
                actual: 3
            })
        ));

        block.height = 1;
        block.parent_hash = [9u8; 32];
        assert!(matches!(
            execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]),
            Err(ExecutionError::WrongParent)
        ));
    }

    #[test]
    fn duplicate_transaction_is_rejected() {
        let (parent, _treasury, sender, recipient) = setup();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        let (_, block) = build_block(0, [0u8; 32], &parent, &[tx, tx]);

        assert!(matches!(
            execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx, tx]),
            Err(ExecutionError::DuplicateTransaction)
        ));
    }

    #[test]
    fn failed_transaction_is_atomic_and_receipted() {
        let (parent, _treasury, sender, recipient) = setup();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 2_000, 5, 0);
        let (_, block) = build_block(0, [0u8; 32], &parent, &[tx]);

        let (state, executed) = execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]).unwrap();

        assert_eq!(
            state.account(&sender).unwrap(),
            parent.account(&sender).unwrap()
        );
        assert_eq!(
            state.account(&recipient).unwrap(),
            parent.account(&recipient).unwrap()
        );
        assert_eq!(executed.receipts.len(), 1);
        assert!(!executed.receipts[0].success);
        assert_eq!(executed.receipts[0].error_code, 11);
    }

    #[test]
    fn receipt_is_fixed_width_and_canonical() {
        let receipt = Receipt {
            transaction_id: [7u8; 32],
            success: true,
            fee: 5,
            error_code: 0,
        };
        let canonical = receipt.to_canonical_bytes();
        assert_eq!(canonical.len(), RECEIPT_LENGTH);
        assert_eq!(&canonical[33..49], &5u128.to_be_bytes());
        assert_eq!(&canonical[49..53], &0u32.to_be_bytes());
    }

    #[test]
    fn mismatched_transaction_commitment_is_rejected() {
        let (parent, _treasury, sender, recipient) = setup();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        let (_, mut block) = build_block(0, [0u8; 32], &parent, &[tx]);
        block.ordered_transaction_commitment = [1u8; 32];

        assert!(matches!(
            execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]),
            Err(ExecutionError::TransactionCommitmentMismatch)
        ));
    }

    #[test]
    fn mismatched_state_root_is_rejected() {
        let (parent, _treasury, sender, recipient) = setup();
        let tx = Transaction::sign([1; 32], 7, sender, recipient, 100, 5, 0);
        let (_, mut block) = build_block(0, [0u8; 32], &parent, &[tx]);
        block.state_root = [2u8; 32];

        assert!(matches!(
            execute_block(&parent, 0, [0u8; 32], 7, &block, &[tx]),
            Err(ExecutionError::StateRootMismatch)
        ));
    }
}

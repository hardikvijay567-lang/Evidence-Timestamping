#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Vec, BytesN, Address};

#[contracttype]
#[derive(Clone)]
pub struct EvidenceRecord {
    pub hash: BytesN<32>,   // SHA-256 hash (or similar)
    pub timestamp: u64,
    pub submitter: Address,
}

#[contract]
pub struct EvidenceContract;

#[contractimpl]
impl EvidenceContract {

    // Store evidence hash with timestamp
    pub fn store_evidence(env: Env, hash: BytesN<32>, submitter: Address) {
        let timestamp = env.ledger().timestamp();

        let record = EvidenceRecord {
            hash: hash.clone(),
            timestamp,
            submitter: submitter.clone(),
        };

        // Use hash as key
        env.storage().persistent().set(&hash, &record);
    }

    // Retrieve stored evidence
    pub fn get_evidence(env: Env, hash: BytesN<32>) -> Option<EvidenceRecord> {
        env.storage().persistent().get(&hash)
    }

    // Check if evidence exists
    pub fn exists(env: Env, hash: BytesN<32>) -> bool {
        env.storage().persistent().has(&hash)
    }
}
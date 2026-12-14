//! Purchases are kept in pages of 128 records of 34 bytes each (version,
//! fingerprint, status), so that many of them cost little to keep.
use soroban_sdk::{contracttype, Address, Bytes, BytesN, Env, Vec};

pub const PAGE: u32 = 128;
const RECORD: u32 = 34;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Status {
    Active = 0,
    Cancelled = 1,
    /// For what can be used only once.
    Used = 2,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Purchase {
    pub v: u32,
    pub fingerprint: BytesN<32>,
    pub status: Status,
}

#[contracttype]
#[derive(Clone)]
pub enum Key {
    /// The CMS contract whose operators may write.
    Cms,
    Count,
    /// Where a purchase is in the pages.
    At(BytesN<32>),
    Page(u32),
}

pub fn cms(env: &Env) -> Address {
    env.storage().instance().get(&Key::Cms).unwrap()
}

pub fn count(env: &Env) -> u32 {
    env.storage().persistent().get(&Key::Count).unwrap_or(0)
}

pub fn position(env: &Env, fingerprint: &BytesN<32>) -> Option<u32> {
    env.storage()
        .persistent()
        .get(&Key::At(fingerprint.clone()))
}

fn page(env: &Env, number: u32) -> Bytes {
    env.storage()
        .persistent()
        .get(&Key::Page(number))
        .unwrap_or(Bytes::new(env))
}

/// Writes a new record at the end.
pub fn add(env: &Env, v: u8, fingerprint: &BytesN<32>) {
    let at = count(env);
    let mut records = page(env, at / PAGE);
    records.push_back(v);
    records.extend_from_array(&fingerprint.to_array());
    records.push_back(Status::Active as u8);
    let storage = env.storage().persistent();
    storage.set(&Key::Page(at / PAGE), &records);
    storage.set(&Key::At(fingerprint.clone()), &at);
    storage.set(&Key::Count, &(at + 1));
}

pub fn set_status(env: &Env, at: u32, status: Status) {
    let mut records = page(env, at / PAGE);
    records.set((at % PAGE) * RECORD + RECORD - 1, status as u8);
    env.storage()
        .persistent()
        .set(&Key::Page(at / PAGE), &records);
}

fn record(env: &Env, records: &Bytes, i: u32) -> Purchase {
    let start = i * RECORD;
    let mut fingerprint = [0u8; 32];
    records
        .slice(start + 1..start + 33)
        .copy_into_slice(&mut fingerprint);
    Purchase {
        v: records.get(start).unwrap() as u32,
        fingerprint: BytesN::from_array(env, &fingerprint),
        status: match records.get(start + RECORD - 1).unwrap() {
            0 => Status::Active,
            2 => Status::Used,
            _ => Status::Cancelled,
        },
    }
}

pub fn read(env: &Env, at: u32) -> Purchase {
    record(env, &page(env, at / PAGE), at % PAGE)
}

pub fn read_page(env: &Env, number: u32) -> Vec<Purchase> {
    let records = page(env, number);
    let mut out = Vec::new(env);
    for i in 0..records.len() / RECORD {
        out.push_back(record(env, &records, i));
    }
    out
}

/// Keeps a page and where its records are from being archived.
pub fn extend(env: &Env, number: u32) {
    let max = env.storage().max_ttl();
    env.storage().instance().extend_ttl(max / 2, max);
    let storage = env.storage().persistent();
    if storage.has(&Key::Count) {
        storage.extend_ttl(&Key::Count, max / 2, max);
    }
    if !storage.has(&Key::Page(number)) {
        return;
    }
    storage.extend_ttl(&Key::Page(number), max / 2, max);
    for found in read_page(env, number).iter() {
        storage.extend_ttl(&Key::At(found.fingerprint), max / 2, max);
    }
}

use soroban_sdk::{contracttype, xdr::ToXdr, Address, BytesN, Env};

#[contracttype]
#[derive(Clone)]
pub(crate) enum Key {
    Platform,
    Usdc,
    Eurc,
    Rule(Address),
    Ref(Address, BytesN<32>),
    Seq(Address),
    Receipt(Address, u64),
    Order(Address, BytesN<32>),
}

/// A seller's rule, set only by the seller. It applies to later sales.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    pub clan: Option<Address>,
    pub version: u32,
}

/// The agent recorded for a buyer of one seller, until `until` (a ledger).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Referral {
    pub agent: Address,
    pub until: u32,
}

/// One sale. Nothing personal: the buyer appears as `buyer_hash` (sha256 of the
/// address, to check a refund goes back to the payer) and `buyer_ref` (a keyed
/// hash made by the seller's app; see the design).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub number: u64,
    pub order: BytesN<32>,
    pub item: BytesN<32>,
    pub kind: u32,
    pub asset: Address,
    pub amount: i128,
    pub platform: i128,
    pub clan: i128,
    pub clan_to: Option<Address>,
    pub agent: i128,
    pub agent_to: Option<Address>,
    pub seller: i128,
    pub buyer_hash: BytesN<32>,
    pub buyer_ref: BytesN<32>,
    pub rule_version: u32,
    pub ledger: u32,
    pub refunded: i128,
}

pub(crate) fn keep_long<K: soroban_sdk::IntoVal<Env, soroban_sdk::Val>>(
    env: &Env,
    key: &K,
) {
    let max = env.storage().max_ttl();
    env.storage().persistent().extend_ttl(key, max, max);
    env.storage().instance().extend_ttl(max, max);
}

pub(crate) fn hash_of(env: &Env, who: &Address) -> BytesN<32> {
    env.crypto().sha256(&who.clone().to_xdr(env)).into()
}

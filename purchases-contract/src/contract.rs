use crate::error::Error;
use crate::store::{self, Key, Purchase, Status};
use soroban_sdk::{
    contract, contractclient, contractimpl, panic_with_error, Address, BytesN,
    Env, Vec,
};

/// What this contract asks of the CMS.
#[contractclient(name = "CmsClient")]
#[allow(dead_code)] // only the generated client is used
pub trait Cms {
    fn is_operator(env: Env, address: Address) -> bool;
}

#[contract]
pub struct Purchases;

#[contractimpl]
impl Purchases {
    pub fn __constructor(env: Env, cms: Address) {
        env.storage().instance().set(&Key::Cms, &cms);
    }

    pub fn cms(env: Env) -> Address {
        store::cms(&env)
    }

    /// Records a purchase. Recording one again changes nothing, also when it
    /// was cancelled or used.
    pub fn add_purchase(
        env: Env,
        operator: Address,
        v: u32,
        fingerprint: BytesN<32>,
    ) {
        require_operator(&env, &operator);
        if v == 0 || v > 255 {
            panic_with_error!(&env, Error::BadVersion);
        }
        if store::position(&env, &fingerprint).is_none() {
            store::add(&env, v as u8, &fingerprint);
        }
    }

    /// Any appointed operator may, so that a new one can handle refunds.
    pub fn set_status(
        env: Env,
        operator: Address,
        fingerprint: BytesN<32>,
        status: Status,
    ) {
        require_operator(&env, &operator);
        let Some(at) = store::position(&env, &fingerprint) else {
            panic_with_error!(&env, Error::NoPurchase);
        };
        store::set_status(&env, at, status);
    }

    pub fn purchase(env: Env, fingerprint: BytesN<32>) -> Option<Purchase> {
        store::position(&env, &fingerprint).map(|at| store::read(&env, at))
    }

    pub fn purchases(env: Env, page: u32) -> Vec<Purchase> {
        store::read_page(&env, page)
    }

    pub fn purchase_count(env: Env) -> u32 {
        store::count(&env)
    }

    /// Anyone may pay to keep a page alive.
    pub fn extend_ttl(env: Env, page: u32) {
        store::extend(&env, page);
    }
}

fn require_operator(env: &Env, operator: &Address) {
    operator.require_auth();
    if !CmsClient::new(env, &store::cms(env)).is_operator(operator) {
        panic_with_error!(env, Error::NotOperator);
    }
}

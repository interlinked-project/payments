use crate::{Purchases, PurchasesClient, Status};
use soroban_sdk::{contract, contractimpl, testutils::Address as _};
use soroban_sdk::{Address, BytesN, Env};

/// Stands for the CMS: it knows one operator.
#[contract]
struct Cms;

#[contractimpl]
impl Cms {
    pub fn __constructor(env: Env, operator: Address) {
        env.storage().instance().set(&0u32, &operator);
    }

    pub fn is_operator(env: Env, address: Address) -> bool {
        env.storage().instance().get::<_, Address>(&0u32) == Some(address)
    }
}

fn setup(env: &Env) -> (PurchasesClient<'_>, Address) {
    let operator = Address::generate(env);
    let cms = env.register(Cms, (operator.clone(),));
    let list = env.register(Purchases, (cms,));
    (PurchasesClient::new(env, &list), operator)
}

fn fingerprint(env: &Env, n: u8) -> BytesN<32> {
    BytesN::from_array(env, &[n; 32])
}

#[test]
fn a_purchase_is_recorded_once_and_its_status_changes() {
    let env = Env::default();
    env.mock_all_auths();
    let (list, operator) = setup(&env);
    let fp = fingerprint(&env, 1);

    assert!(list.purchase(&fp).is_none());
    list.add_purchase(&operator, &1, &fp);
    list.set_status(&operator, &fp, &Status::Cancelled);
    list.add_purchase(&operator, &1, &fp);
    assert_eq!(list.purchase(&fp).unwrap().status, Status::Cancelled);
    assert_eq!(list.purchase_count(), 1);
    list.set_status(&operator, &fp, &Status::Used);
    assert_eq!(list.purchases(&0).get_unchecked(0).status, Status::Used);
    list.extend_ttl(&0);
}

#[test]
fn pages_hold_128_records() {
    let env = Env::default();
    env.mock_all_auths();
    let (list, operator) = setup(&env);
    env.cost_estimate().disable_resource_limits();

    for n in 0..130u8 {
        list.add_purchase(&operator, &1, &fingerprint(&env, n));
    }
    assert_eq!(list.purchases(&0).len(), 128);
    assert_eq!(list.purchases(&1).len(), 2);
    let found = list.purchase(&fingerprint(&env, 129)).unwrap();
    assert_eq!(found.status, Status::Active);
}

#[test]
fn only_an_appointed_operator_writes() {
    let env = Env::default();
    env.mock_all_auths();
    let (list, operator) = setup(&env);
    let stranger = Address::generate(&env);
    let fp = fingerprint(&env, 1);

    assert!(list.try_add_purchase(&stranger, &1, &fp).is_err());
    assert!(list.try_add_purchase(&operator, &0, &fp).is_err());
    assert!(list.try_set_status(&operator, &fp, &Status::Used).is_err());
    env.set_auths(&[]);
    assert!(list.try_add_purchase(&operator, &1, &fp).is_err());
    assert_eq!(list.purchase_count(), 0);
}

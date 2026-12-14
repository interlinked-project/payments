extern crate std;

use crate::contract::{Pay, PayClient};
use crate::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, BytesN, Env,
};

struct Setup {
    env: Env,
    pay: PayClient<'static>,
    platform: Address,
    eurc: Address,
    usdc: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    // long enough that a 12-month jump keeps every entry alive
    env.ledger().with_mut(|l| {
        l.min_persistent_entry_ttl = 10_000_000;
        l.min_temp_entry_ttl = 10_000_000;
        l.max_entry_ttl = 20_000_000;
    });
    let issuer = Address::generate(&env);
    let eurc = env
        .register_stellar_asset_contract_v2(issuer.clone())
        .address();
    let usdc = env.register_stellar_asset_contract_v2(issuer).address();
    let platform = Address::generate(&env);
    let id = env.register(Pay, (platform.clone(), usdc.clone(), eurc.clone()));
    let pay = PayClient::new(&env, &id);
    Setup {
        env,
        pay,
        platform,
        eurc,
        usdc,
    }
}

impl Setup {
    fn buyer(&self, amount: i128) -> Address {
        let b = Address::generate(&self.env);
        StellarAssetClient::new(&self.env, &self.eurc).mint(&b, &amount);
        StellarAssetClient::new(&self.env, &self.usdc).mint(&b, &amount);
        b
    }
    fn balance(&self, who: &Address) -> i128 {
        TokenClient::new(&self.env, &self.eurc).balance(who)
    }
    fn id(&self, n: u8) -> BytesN<32> {
        BytesN::from_array(&self.env, &[n; 32])
    }
}

const PRICE: i128 = 90_0000000; // 90 EURC

#[test]
fn shares_add_up_and_rounding_goes_to_seller() {
    let s = shares(1_000_001, true, true);
    assert_eq!(s.platform + s.clan + s.agent + s.seller, 1_000_001);
    assert_eq!((s.platform, s.clan, s.agent), (50_000, 20_000, 50_000));
    assert_eq!(s.seller, 880_001);
    let plain = shares(PRICE, false, false);
    assert_eq!((plain.platform, plain.seller), (4_5000000, 85_5000000));
}

#[test]
fn plain_sale_pays_seller_and_platform_directly() {
    let t = setup();
    let buyer = t.buyer(PRICE);
    let seller = Address::generate(&t.env);
    let n = t.pay.pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &None,
        &t.id(3),
    );
    assert_eq!(n, 1);
    assert_eq!(t.balance(&buyer), 0);
    assert_eq!(t.balance(&t.platform), 4_5000000);
    assert_eq!(t.balance(&seller), 85_5000000);
    assert_eq!(t.balance(&t.pay.address), 0, "the contract holds nothing");
    let r = t.pay.receipt(&seller, &1).unwrap();
    assert_eq!(
        (r.amount, r.platform, r.clan, r.agent, r.seller),
        (PRICE, 4_5000000, 0, 0, 85_5000000)
    );
    assert_eq!(r.order, t.id(2));
    assert_eq!(r.buyer_ref, t.id(3));
    assert_eq!(t.pay.order(&seller, &t.id(2)), Some(1));
}

#[test]
fn clan_and_agent_shares() {
    let t = setup();
    let seller = Address::generate(&t.env);
    let clan = Address::generate(&t.env);
    let agent = Address::generate(&t.env);
    assert_eq!(t.pay.set_rule(&seller, &Some(clan.clone())).version, 1);
    let buyer = t.buyer(2 * PRICE);
    t.pay.pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &Some(agent.clone()),
        &t.id(3),
    );
    assert_eq!(t.balance(&clan), 1_8000000);
    assert_eq!(t.balance(&agent), 4_5000000);
    assert_eq!(t.balance(&seller), 79_2000000);
    // a second purchase pays the first agent, even if another is named
    let other = Address::generate(&t.env);
    t.pay.pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(4),
        &Some(other.clone()),
        &t.id(5),
    );
    assert_eq!(t.balance(&agent), 9_0000000);
    assert_eq!(t.balance(&other), 0);
}

#[test]
fn referral_expires_after_twelve_months() {
    let t = setup();
    let seller = Address::generate(&t.env);
    let agent = Address::generate(&t.env);
    let buyer = t.buyer(2 * PRICE);
    t.pay.pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &Some(agent.clone()),
        &t.id(3),
    );
    t.env
        .ledger()
        .with_mut(|l| l.sequence_number += AGENT_LEDGERS);
    assert!(t.pay.referral(&seller, &buyer).is_none());
    t.pay.pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(4),
        &None,
        &t.id(5),
    );
    assert_eq!(t.balance(&agent), 4_5000000, "no share after expiry");
}

#[test]
fn usdc_is_accepted_too() {
    let t = setup();
    let buyer = t.buyer(PRICE);
    let seller = Address::generate(&t.env);
    t.pay.pay(
        &buyer,
        &seller,
        &t.usdc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &None,
        &t.id(3),
    );
    assert_eq!(
        TokenClient::new(&t.env, &t.usdc).balance(&seller),
        85_5000000
    );
}

#[test]
fn wrong_asset_is_refused() {
    let t = setup();
    let other = t
        .env
        .register_stellar_asset_contract_v2(Address::generate(&t.env))
        .address();
    let buyer = t.buyer(PRICE);
    let seller = Address::generate(&t.env);
    let r = t.pay.try_pay(
        &buyer,
        &seller,
        &other,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &None,
        &t.id(3),
    );
    assert_eq!(
        r,
        Err(Ok(soroban_sdk::Error::from_contract_error(
            Error::WrongAsset as u32
        )))
    );
}

#[test]
fn too_small_is_refused() {
    let t = setup();
    let buyer = t.buyer(PRICE);
    let seller = Address::generate(&t.env);
    let r = t.pay.try_pay(
        &buyer,
        &seller,
        &t.eurc,
        &(MIN_AMOUNT - 1),
        &1,
        &t.id(1),
        &t.id(2),
        &None,
        &t.id(3),
    );
    assert_eq!(
        r,
        Err(Ok(soroban_sdk::Error::from_contract_error(
            Error::TooSmall as u32
        )))
    );
}

#[test]
fn double_order_is_refused() {
    let t = setup();
    let buyer = t.buyer(2 * PRICE);
    let seller = Address::generate(&t.env);
    t.pay.pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &None,
        &t.id(3),
    );
    let r = t.pay.try_pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &None,
        &t.id(3),
    );
    assert_eq!(
        r,
        Err(Ok(soroban_sdk::Error::from_contract_error(
            Error::OrderUsed as u32
        )))
    );
    assert_eq!(t.balance(&buyer), PRICE, "charged once");
}

#[test]
fn self_referral_is_refused() {
    let t = setup();
    let buyer = t.buyer(PRICE);
    let seller = Address::generate(&t.env);
    let r = t.pay.try_pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &Some(buyer.clone()),
        &t.id(3),
    );
    assert_eq!(
        r,
        Err(Ok(soroban_sdk::Error::from_contract_error(
            Error::SelfReferral as u32
        )))
    );
}

#[test]
fn refund_by_seller_to_the_payer_only() {
    let t = setup();
    let buyer = t.buyer(PRICE);
    let seller = Address::generate(&t.env);
    t.pay.pay(
        &buyer,
        &seller,
        &t.eurc,
        &PRICE,
        &1,
        &t.id(1),
        &t.id(2),
        &None,
        &t.id(3),
    );
    let stranger = Address::generate(&t.env);
    assert_eq!(
        t.pay.try_refund(&seller, &1, &stranger, &1_0000000),
        Err(Ok(soroban_sdk::Error::from_contract_error(
            Error::NotTheBuyer as u32
        )))
    );
    t.pay.refund(&seller, &1, &buyer, &50_0000000);
    assert_eq!(t.balance(&buyer), 50_0000000);
    assert_eq!(
        t.pay.try_refund(&seller, &1, &buyer, &50_0000000),
        Err(Ok(soroban_sdk::Error::from_contract_error(
            Error::RefundTooBig as u32
        )))
    );
    assert_eq!(t.pay.receipt(&seller, &1).unwrap().refunded, 50_0000000);
}

#[test]
fn platform_sale_goes_whole_to_platform() {
    let t = setup();
    let buyer = t.buyer(120_0000000);
    let n = t.pay.pay_platform(
        &buyer,
        &t.eurc,
        &120_0000000,
        &t.id(9),
        &t.id(8),
        &t.id(7),
    );
    assert_eq!(n, 1);
    assert_eq!(t.balance(&t.platform), 120_0000000);
    assert_eq!(
        t.pay.receipt(&t.platform, &1).unwrap().platform,
        120_0000000
    );
}

#[test]
fn only_the_seller_sets_the_rule() {
    let env = Env::default();
    let id = env.register(
        Pay,
        (
            Address::generate(&env),
            Address::generate(&env),
            Address::generate(&env),
        ),
    );
    let pay = PayClient::new(&env, &id);
    let seller = Address::generate(&env);
    assert!(
        pay.try_set_rule(&seller, &None).is_err(),
        "needs the seller's signature"
    );
}

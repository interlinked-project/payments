use soroban_sdk::{
    contract, contractimpl, panic_with_error, symbol_short, token, Address,
    BytesN, Env,
};

use crate::error::Error;
use crate::shares::{shares, Shares, AGENT_LEDGERS, KIND_PLATFORM, MIN_AMOUNT};
use crate::store::{hash_of, keep_long, Key, Receipt, Referral, Rule};

#[contract]
pub struct Pay;

#[contractimpl]
impl Pay {
    /// Sets the platform's address and the two accepted assets, once.
    pub fn __constructor(
        env: Env,
        platform: Address,
        usdc: Address,
        eurc: Address,
    ) {
        let s = env.storage().instance();
        s.set(&Key::Platform, &platform);
        s.set(&Key::Usdc, &usdc);
        s.set(&Key::Eurc, &eurc);
    }

    pub fn platform(env: Env) -> Address {
        env.storage().instance().get(&Key::Platform).unwrap()
    }

    pub fn assets(env: Env) -> (Address, Address) {
        let s = env.storage().instance();
        (s.get(&Key::Usdc).unwrap(), s.get(&Key::Eurc).unwrap())
    }

    /// The seller sets their clan (or none). Later sales use it.
    pub fn set_rule(env: Env, seller: Address, clan: Option<Address>) -> Rule {
        seller.require_auth();
        let key = Key::Rule(seller);
        let old: Option<Rule> = env.storage().persistent().get(&key);
        let rule = Rule {
            clan,
            version: old.map(|r| r.version + 1).unwrap_or(1),
        };
        env.storage().persistent().set(&key, &rule);
        keep_long(&env, &key);
        rule
    }

    pub fn rule(env: Env, seller: Address) -> Rule {
        env.storage()
            .persistent()
            .get(&Key::Rule(seller))
            .unwrap_or(Rule {
                clan: None,
                version: 0,
            })
    }

    /// The agent recorded for this buyer of this seller, if still valid.
    pub fn referral(
        env: Env,
        seller: Address,
        buyer: Address,
    ) -> Option<Referral> {
        let r: Option<Referral> = env
            .storage()
            .persistent()
            .get(&Key::Ref(seller, hash_of(&env, &buyer)));
        r.filter(|r| env.ledger().sequence() < r.until)
    }

    /// The buyer pays `amount` of `asset` for `item` from `seller`. Returns the
    /// receipt number.
    #[allow(clippy::too_many_arguments)]
    pub fn pay(
        env: Env,
        buyer: Address,
        seller: Address,
        asset: Address,
        amount: i128,
        kind: u32,
        item: BytesN<32>,
        order: BytesN<32>,
        agent: Option<Address>,
        buyer_ref: BytesN<32>,
    ) -> u64 {
        buyer.require_auth();
        let rule = Self::rule(env.clone(), seller.clone());
        let mut referral =
            Self::referral(env.clone(), seller.clone(), buyer.clone());
        if referral.is_none() {
            if let Some(a) = agent {
                if a == buyer || a == seller {
                    panic_with_error!(&env, Error::SelfReferral);
                }
                let r = Referral {
                    agent: a,
                    until: env.ledger().sequence() + AGENT_LEDGERS,
                };
                let key = Key::Ref(seller.clone(), hash_of(&env, &buyer));
                env.storage().persistent().set(&key, &r);
                keep_long(&env, &key);
                referral = Some(r);
            }
        }
        let clan_to = rule.clan.clone();
        let agent_to = referral.map(|r| r.agent);
        Self::settle(
            &env,
            buyer,
            seller,
            asset,
            amount,
            kind,
            item,
            order,
            clan_to,
            agent_to,
            buyer_ref,
            rule.version,
            false,
        )
    }

    /// A sale with no split, such as a clan licence: everything to the platform,
    /// with the receipt under the platform.
    pub fn pay_platform(
        env: Env,
        buyer: Address,
        asset: Address,
        amount: i128,
        item: BytesN<32>,
        order: BytesN<32>,
        buyer_ref: BytesN<32>,
    ) -> u64 {
        buyer.require_auth();
        let platform = Self::platform(env.clone());
        Self::settle(
            &env,
            buyer,
            platform,
            asset,
            amount,
            KIND_PLATFORM,
            item,
            order,
            None,
            None,
            buyer_ref,
            0,
            true,
        )
    }

    /// The seller pays a buyer back, from the seller's own address, up to what
    /// the sale was. `buyer` must be the address that paid.
    pub fn refund(
        env: Env,
        seller: Address,
        number: u64,
        buyer: Address,
        amount: i128,
    ) {
        seller.require_auth();
        let key = Key::Receipt(seller.clone(), number);
        let mut r: Receipt = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| panic_with_error!(&env, Error::NoReceipt));
        if hash_of(&env, &buyer) != r.buyer_hash {
            panic_with_error!(&env, Error::NotTheBuyer);
        }
        if amount <= 0 || r.refunded + amount > r.amount {
            panic_with_error!(&env, Error::RefundTooBig);
        }
        token::Client::new(&env, &r.asset).transfer(&seller, &buyer, &amount);
        r.refunded += amount;
        env.storage().persistent().set(&key, &r);
        keep_long(&env, &key);
        env.events()
            .publish((symbol_short!("refund"), seller), (number, amount));
    }

    pub fn receipt(env: Env, seller: Address, number: u64) -> Option<Receipt> {
        env.storage()
            .persistent()
            .get(&Key::Receipt(seller, number))
    }

    /// The receipt number of an order, if it was paid.
    pub fn order(env: Env, seller: Address, order: BytesN<32>) -> Option<u64> {
        env.storage().persistent().get(&Key::Order(seller, order))
    }

    pub fn count(env: Env, seller: Address) -> u64 {
        env.storage()
            .persistent()
            .get(&Key::Seq(seller))
            .unwrap_or(0)
    }
}

impl Pay {
    #[allow(clippy::too_many_arguments)]
    fn settle(
        env: &Env,
        buyer: Address,
        seller: Address,
        asset: Address,
        amount: i128,
        kind: u32,
        item: BytesN<32>,
        order: BytesN<32>,
        clan_to: Option<Address>,
        agent_to: Option<Address>,
        buyer_ref: BytesN<32>,
        rule_version: u32,
        all_to_platform: bool,
    ) -> u64 {
        let (usdc, eurc) = Self::assets(env.clone());
        if asset != usdc && asset != eurc {
            panic_with_error!(env, Error::WrongAsset);
        }
        if amount < MIN_AMOUNT {
            panic_with_error!(env, Error::TooSmall);
        }
        let order_key = Key::Order(seller.clone(), order.clone());
        if env.storage().persistent().has(&order_key) {
            panic_with_error!(env, Error::OrderUsed);
        }
        let platform = Self::platform(env.clone());
        let s = if all_to_platform {
            Shares {
                platform: amount,
                clan: 0,
                agent: 0,
                seller: 0,
            }
        } else {
            shares(amount, clan_to.is_some(), agent_to.is_some())
        };
        let t = token::Client::new(env, &asset);
        t.transfer(&buyer, &platform, &s.platform);
        if let Some(c) = &clan_to {
            t.transfer(&buyer, c, &s.clan);
        }
        if let Some(a) = &agent_to {
            t.transfer(&buyer, a, &s.agent);
        }
        if s.seller > 0 {
            t.transfer(&buyer, &seller, &s.seller);
        }

        let seq_key = Key::Seq(seller.clone());
        let number: u64 =
            env.storage().persistent().get(&seq_key).unwrap_or(0) + 1;
        env.storage().persistent().set(&seq_key, &number);
        keep_long(env, &seq_key);
        let receipt = Receipt {
            number,
            order: order.clone(),
            item,
            kind,
            asset,
            amount,
            platform: s.platform,
            clan: s.clan,
            clan_to,
            agent: s.agent,
            agent_to,
            seller: s.seller,
            buyer_hash: hash_of(env, &buyer),
            buyer_ref,
            rule_version,
            ledger: env.ledger().sequence(),
            refunded: 0,
        };
        let key = Key::Receipt(seller.clone(), number);
        env.storage().persistent().set(&key, &receipt);
        keep_long(env, &key);
        env.storage().persistent().set(&order_key, &number);
        keep_long(env, &order_key);
        env.events().publish(
            (symbol_short!("receipt"), seller),
            (number, order, amount),
        );
        number
    }
}

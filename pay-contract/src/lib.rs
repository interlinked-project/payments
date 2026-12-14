//! `pay`: one release of the non-custodial payment layer (docs/cms/payment-layer.md).
//!
//! The buyer signs. In that one call the buyer's USDC or EURC goes straight from
//! the buyer's address to each party: the platform, the seller's clan if the
//! seller set one, an agent if the buyer was referred, and the seller. The
//! contract never holds money. It has no admin, no upgrade, no mint and no
//! clawback: the shares are constants of this code, and the platform address
//! and the two assets are set once at creation with no setter. A new release
//! is a new contract.
#![no_std]

mod contract;
mod error;
mod shares;
mod store;
#[cfg(test)]
mod test;

pub use contract::{Pay, PayClient};
pub use error::Error;
pub use shares::{
    shares, Shares, AGENT_BPS, AGENT_LEDGERS, CLAN_BPS, KIND_PLATFORM,
    MIN_AMOUNT, PLATFORM_BPS,
};
pub use store::{Receipt, Referral, Rule};

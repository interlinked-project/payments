//! The split of a price, fixed in this release's code.

/// Shares in basis points of the price.
pub const PLATFORM_BPS: i128 = 500;
pub const CLAN_BPS: i128 = 200;
/// The agent's share comes out of the seller's share.
pub const AGENT_BPS: i128 = 500;
pub(crate) const BPS: i128 = 10_000;
/// The smallest price, 0.1 of a 7-decimal asset, so no share rounds to nothing.
pub const MIN_AMOUNT: i128 = 1_000_000;
/// How long a referral lasts: about 12 months of 5-second ledgers.
pub const AGENT_LEDGERS: u32 = 365 * 17_280;

/// Kinds of sale. The contract only records them.
pub const KIND_PLATFORM: u32 = 0;

/// The shares of a price.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Shares {
    pub platform: i128,
    pub clan: i128,
    pub agent: i128,
    pub seller: i128,
}

/// Works out the shares; the seller gets what rounding leaves.
pub fn shares(amount: i128, with_clan: bool, with_agent: bool) -> Shares {
    let platform = amount * PLATFORM_BPS / BPS;
    let clan = if with_clan {
        amount * CLAN_BPS / BPS
    } else {
        0
    };
    let agent = if with_agent {
        amount * AGENT_BPS / BPS
    } else {
        0
    };
    Shares {
        platform,
        clan,
        agent,
        seller: amount - platform - clan - agent,
    }
}

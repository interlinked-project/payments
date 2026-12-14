//! Who has paid one seller. A purchase is a
//! fingerprint and a status: nothing here names a buyer or a wallet. Who may
//! record one is the CMS contract's list of operators.
//!
//! No key can change this contract or what it holds, other than an appointed
//! operator adding a purchase or changing its status.
#![no_std]

mod contract;
mod error;
mod store;
#[cfg(test)]
mod test;

pub use crate::contract::{Purchases, PurchasesClient};
pub use crate::error::Error;
pub use crate::store::{Purchase, Status};

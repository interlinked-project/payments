use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    NotOperator = 1,
    /// The record's version is not from 1 to 255.
    BadVersion = 2,
    NoPurchase = 3,
}

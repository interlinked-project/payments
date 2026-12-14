use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    WrongAsset = 1,
    TooSmall = 2,
    OrderUsed = 3,
    NoReceipt = 4,
    RefundTooBig = 5,
    NotTheBuyer = 6,
    SelfReferral = 7,
}

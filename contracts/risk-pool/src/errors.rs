use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InsufficientDeposit = 4,
    InsufficientShares = 5,
    InsufficientLiquidity = 6,
    LockupPeriodActive = 7,
    CapitalAdequacyBreach = 8,
    ShareNotFound = 9,
    InvalidAmount = 10,
    PoolEmpty = 11,
    InternalError = 12,
}

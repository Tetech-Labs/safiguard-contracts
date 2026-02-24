use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidCoverageAmount = 4,
    InvalidCoverageType = 5,
    InvalidRegion = 6,
    InvalidDuration = 7,
    InsufficientPremium = 8,
    PolicyNotFound = 9,
    PolicyNotActive = 10,
    PolicyExpired = 11,
    PolicyAlreadyCancelled = 12,
    PayoutAlreadyProcessed = 13,
    OracleDataStale = 14,
    InternalError = 15,
}

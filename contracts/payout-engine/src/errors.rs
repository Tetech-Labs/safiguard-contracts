use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidSeverity = 4,
    InvalidAmount = 5,
    PayoutNotFound = 6,
    PayoutAlreadyProcessed = 7,
    InsufficientPoolFunds = 8,
    PolicyNotFound = 9,
    BatchTooLarge = 10,
    InternalError = 11,
}

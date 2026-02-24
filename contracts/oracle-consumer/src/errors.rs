use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    OperatorNotRegistered = 4,
    OperatorAlreadyRegistered = 5,
    OperatorInactive = 6,
    InvalidRegion = 7,
    DataStale = 8,
    ConsensusNotReached = 9,
    InvalidData = 10,
    TooManyOperators = 11,
    ReportNotFound = 12,
    InternalError = 13,
}

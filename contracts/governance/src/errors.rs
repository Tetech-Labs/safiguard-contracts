use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    ProposalNotFound = 4,
    ProposalNotActive = 5,
    ProposalExpired = 6,
    AlreadyVoted = 7,
    VotingPeriodNotEnded = 8,
    QuorumNotReached = 9,
    InvalidProposal = 10,
    ProposalAlreadyFinalized = 11,
    InsufficientVotingPower = 12,
    InternalError = 13,
}

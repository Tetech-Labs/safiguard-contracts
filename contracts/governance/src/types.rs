use soroban_sdk::{contracttype, Address, String};

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum ProposalStatus {
    Active,
    Passed,
    Rejected,
    Executed,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum ProposalType {
    ParameterChange,
    ContractUpgrade,
    OperatorChange,
    EmergencyAction,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Proposal {
    pub id: u64,
    pub proposer: Address,
    pub title: String,
    pub description: String,
    pub proposal_type: ProposalType,
    pub votes_for: i128,
    pub votes_against: i128,
    pub start_timestamp: u64,
    pub end_timestamp: u64,
    pub status: ProposalStatus,
    pub quorum: i128,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Vote {
    pub voter: Address,
    pub proposal_id: u64,
    pub support: bool,
    pub weight: i128,
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    ProposalCount,
    Proposal(u64),
    Vote(u64, Address), // (proposal_id, voter)
    VotingPeriod,
    MinQuorum,
    VoterWeight(Address),
}

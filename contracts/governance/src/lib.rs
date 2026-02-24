#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Env, String};

mod errors;
mod events;
mod types;

#[cfg(test)]
mod test;

use errors::ContractError;
use types::{DataKey, Proposal, ProposalStatus, ProposalType, Vote};

#[contract]
pub struct GovernanceContract;

#[contractimpl]
impl GovernanceContract {
    /// Initialize governance with admin, voting period, and quorum
    pub fn initialize(
        env: Env,
        admin: Address,
        voting_period_seconds: u64,
        min_quorum: i128,
    ) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::VotingPeriod, &voting_period_seconds);
        env.storage()
            .instance()
            .set(&DataKey::MinQuorum, &min_quorum);
        env.storage()
            .instance()
            .set(&DataKey::ProposalCount, &0_u64);
        Ok(())
    }

    /// Create a new governance proposal
    pub fn create_proposal(
        env: Env,
        proposer: Address,
        title: String,
        description: String,
        proposal_type: u32,
    ) -> Result<u64, ContractError> {
        proposer.require_auth();

        let voting_period: u64 = env
            .storage()
            .instance()
            .get(&DataKey::VotingPeriod)
            .ok_or(ContractError::NotInitialized)?;

        let min_quorum: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MinQuorum)
            .ok_or(ContractError::NotInitialized)?;

        let mut count: u64 = env
            .storage()
            .instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0);
        count += 1;

        let now = env.ledger().timestamp();
        let p_type = match proposal_type {
            0 => ProposalType::ParameterChange,
            1 => ProposalType::ContractUpgrade,
            2 => ProposalType::OperatorChange,
            3 => ProposalType::EmergencyAction,
            _ => return Err(ContractError::InvalidProposal),
        };

        let proposal = Proposal {
            id: count,
            proposer: proposer.clone(),
            title,
            description,
            proposal_type: p_type,
            votes_for: 0,
            votes_against: 0,
            start_timestamp: now,
            end_timestamp: now + voting_period,
            status: ProposalStatus::Active,
            quorum: min_quorum,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(count), &proposal);
        env.storage()
            .instance()
            .set(&DataKey::ProposalCount, &count);

        events::emit_proposal_created(&env, count, &proposer);

        Ok(count)
    }

    /// Cast a vote on a proposal
    pub fn vote(
        env: Env,
        voter: Address,
        proposal_id: u64,
        support: bool,
    ) -> Result<(), ContractError> {
        voter.require_auth();

        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(ContractError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Active {
            return Err(ContractError::ProposalNotActive);
        }

        let now = env.ledger().timestamp();
        if now > proposal.end_timestamp {
            return Err(ContractError::ProposalExpired);
        }

        if env
            .storage()
            .persistent()
            .has(&DataKey::Vote(proposal_id, voter.clone()))
        {
            return Err(ContractError::AlreadyVoted);
        }

        let weight: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::VoterWeight(voter.clone()))
            .unwrap_or(1_0000000); // Default 1 XLM weight

        if support {
            proposal.votes_for += weight;
        } else {
            proposal.votes_against += weight;
        }

        let vote_record = Vote {
            voter: voter.clone(),
            proposal_id,
            support,
            weight,
            timestamp: now,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Vote(proposal_id, voter.clone()), &vote_record);
        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);

        events::emit_vote_cast(&env, proposal_id, &voter, support);

        Ok(())
    }

    /// Finalize a proposal after voting period ends
    pub fn finalize_proposal(env: Env, proposal_id: u64) -> Result<bool, ContractError> {
        let mut proposal: Proposal = env
            .storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(ContractError::ProposalNotFound)?;

        if proposal.status != ProposalStatus::Active {
            return Err(ContractError::ProposalAlreadyFinalized);
        }

        let now = env.ledger().timestamp();
        if now < proposal.end_timestamp {
            return Err(ContractError::VotingPeriodNotEnded);
        }

        let total_votes = proposal.votes_for + proposal.votes_against;
        let passed = total_votes >= proposal.quorum && proposal.votes_for > proposal.votes_against;

        proposal.status = if passed {
            ProposalStatus::Passed
        } else {
            ProposalStatus::Rejected
        };

        env.storage()
            .persistent()
            .set(&DataKey::Proposal(proposal_id), &proposal);

        events::emit_proposal_finalized(&env, proposal_id, passed);

        Ok(passed)
    }

    /// Get a proposal by ID
    pub fn get_proposal(env: Env, proposal_id: u64) -> Result<Proposal, ContractError> {
        env.storage()
            .persistent()
            .get(&DataKey::Proposal(proposal_id))
            .ok_or(ContractError::ProposalNotFound)
    }
}

use soroban_sdk::{symbol_short, Address, Env};

pub fn emit_proposal_created(env: &Env, proposal_id: u64, proposer: &Address) {
    env.events().publish(
        (symbol_short!("gov"), symbol_short!("propose")),
        (proposal_id, proposer.clone()),
    );
}

pub fn emit_vote_cast(env: &Env, proposal_id: u64, voter: &Address, support: bool) {
    env.events().publish(
        (symbol_short!("gov"), symbol_short!("vote")),
        (proposal_id, voter.clone(), support),
    );
}

pub fn emit_proposal_finalized(env: &Env, proposal_id: u64, passed: bool) {
    env.events().publish(
        (symbol_short!("gov"), symbol_short!("final")),
        (proposal_id, passed),
    );
}

use soroban_sdk::{symbol_short, Address, Env};

pub fn emit_policy_created(env: &Env, policy_id: u64, holder: &Address, coverage_amount: i128) {
    env.events().publish(
        (symbol_short!("policy"), symbol_short!("created")),
        (policy_id, holder.clone(), coverage_amount),
    );
}

pub fn emit_policy_triggered(env: &Env, policy_id: u64, severity: u32) {
    env.events().publish(
        (symbol_short!("policy"), symbol_short!("trigger")),
        (policy_id, severity),
    );
}

pub fn emit_payout_processed(env: &Env, policy_id: u64, holder: &Address, amount: i128) {
    env.events().publish(
        (symbol_short!("policy"), symbol_short!("payout")),
        (policy_id, holder.clone(), amount),
    );
}

pub fn emit_policy_cancelled(env: &Env, policy_id: u64, refund_amount: i128) {
    env.events().publish(
        (symbol_short!("policy"), symbol_short!("cancel")),
        (policy_id, refund_amount),
    );
}

pub fn emit_policy_expired(env: &Env, policy_id: u64) {
    env.events().publish(
        (symbol_short!("policy"), symbol_short!("expired")),
        policy_id,
    );
}

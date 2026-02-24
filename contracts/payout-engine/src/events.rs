use soroban_sdk::{symbol_short, Address, Env};

pub fn emit_payout_processed(
    env: &Env,
    payout_id: u64,
    policy_id: u64,
    recipient: &Address,
    amount: i128,
) {
    env.events().publish(
        (symbol_short!("payout"), symbol_short!("process")),
        (payout_id, policy_id, recipient.clone(), amount),
    );
}

pub fn emit_batch_processed(env: &Env, count: u32, total_amount: i128) {
    env.events().publish(
        (symbol_short!("payout"), symbol_short!("batch")),
        (count, total_amount),
    );
}

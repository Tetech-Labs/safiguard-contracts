use soroban_sdk::{symbol_short, Address, Env};

pub fn emit_deposit(env: &Env, holder: &Address, amount: i128, shares_minted: i128) {
    env.events().publish(
        (symbol_short!("pool"), symbol_short!("deposit")),
        (holder.clone(), amount, shares_minted),
    );
}

pub fn emit_withdrawal(env: &Env, holder: &Address, shares_burned: i128, amount_returned: i128) {
    env.events().publish(
        (symbol_short!("pool"), symbol_short!("withdraw")),
        (holder.clone(), shares_burned, amount_returned),
    );
}

pub fn emit_premium_received(env: &Env, policy_id: u64, amount: i128) {
    env.events().publish(
        (symbol_short!("pool"), symbol_short!("premium")),
        (policy_id, amount),
    );
}

pub fn emit_payout_released(env: &Env, policy_id: u64, amount: i128) {
    env.events().publish(
        (symbol_short!("pool"), symbol_short!("payout")),
        (policy_id, amount),
    );
}

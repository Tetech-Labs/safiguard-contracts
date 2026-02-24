use soroban_sdk::{symbol_short, Address, Env};

pub fn emit_data_submitted(env: &Env, operator: &Address, region_id: u32) {
    env.events().publish(
        (symbol_short!("oracle"), symbol_short!("submit")),
        (operator.clone(), region_id),
    );
}

pub fn emit_consensus_reached(env: &Env, region_id: u32, sources: u32) {
    env.events().publish(
        (symbol_short!("oracle"), symbol_short!("consens")),
        (region_id, sources),
    );
}

pub fn emit_operator_registered(env: &Env, operator: &Address) {
    env.events().publish(
        (symbol_short!("oracle"), symbol_short!("reg")),
        operator.clone(),
    );
}

pub fn emit_operator_removed(env: &Env, operator: &Address) {
    env.events().publish(
        (symbol_short!("oracle"), symbol_short!("remove")),
        operator.clone(),
    );
}

#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup_test() -> (Env, Address, RiskPoolContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, RiskPoolContract);
    let client = RiskPoolContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    (env, admin, client)
}

#[test]
fn test_initialize() {
    let (env, admin, client) = setup_test();
    let token = Address::generate(&env);
    let weather_policy = Address::generate(&env);
    let payout_engine = Address::generate(&env);
    client.initialize(&admin, &token, &weather_policy, &payout_engine);
}

#[test]
fn test_get_pool_stats() {
    let (env, admin, client) = setup_test();
    let token = Address::generate(&env);
    let weather_policy = Address::generate(&env);
    let payout_engine = Address::generate(&env);
    client.initialize(&admin, &token, &weather_policy, &payout_engine);

    let stats = client.get_pool_stats();
    assert_eq!(stats.total_deposits, 0);
    assert_eq!(stats.total_shares, 0);
}

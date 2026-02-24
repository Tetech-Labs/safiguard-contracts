#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup_test() -> (Env, Address, PayoutEngineContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, PayoutEngineContract);
    let client = PayoutEngineContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    (env, admin, client)
}

#[test]
fn test_initialize() {
    let (env, admin, client) = setup_test();
    let weather_policy = Address::generate(&env);
    let risk_pool = Address::generate(&env);
    client.initialize(&admin, &weather_policy, &risk_pool);
}

#[test]
fn test_calculate_multiplier() {
    let (_env, admin, client) = setup_test();
    let weather_policy = Address::generate(&_env);
    let risk_pool = Address::generate(&_env);
    client.initialize(&admin, &weather_policy, &risk_pool);

    assert_eq!(client.calculate_multiplier(&1000), 2500); // Low severity
    assert_eq!(client.calculate_multiplier(&3000), 5000); // Medium severity
    assert_eq!(client.calculate_multiplier(&6000), 7500); // High severity
    assert_eq!(client.calculate_multiplier(&9000), 10000); // Critical severity
}

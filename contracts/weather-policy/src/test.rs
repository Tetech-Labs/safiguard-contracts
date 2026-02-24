#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup_test() -> (Env, Address, WeatherPolicyContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, WeatherPolicyContract);
    let client = WeatherPolicyContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    (env, admin, client)
}

#[test]
fn test_initialize() {
    let (env, admin, client) = setup_test();
    let oracle = Address::generate(&env);
    let risk_pool = Address::generate(&env);
    let payout_engine = Address::generate(&env);
    client.initialize(&admin, &oracle, &risk_pool, &payout_engine);
}

#[test]
fn test_calculate_premium() {
    let (_env, admin, client) = setup_test();
    let oracle = Address::generate(&_env);
    let risk_pool = Address::generate(&_env);
    let payout_engine = Address::generate(&_env);
    client.initialize(&admin, &oracle, &risk_pool, &payout_engine);

    let premium = client.calculate_premium(&1_000_0000000_i128, &0_u32, &0_u32);
    assert!(premium > 0);
}

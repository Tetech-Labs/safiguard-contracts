#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup_test() -> (Env, Address, OracleConsumerContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, OracleConsumerContract);
    let client = OracleConsumerContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    (env, admin, client)
}

#[test]
fn test_initialize() {
    let (_env, admin, client) = setup_test();
    client.initialize(&admin, &2_u32, &3600_u64);
}

#[test]
fn test_register_operator() {
    let (env, admin, client) = setup_test();
    client.initialize(&admin, &2_u32, &3600_u64);

    let operator = Address::generate(&env);
    client.register_operator(&operator, &1_u32);
}

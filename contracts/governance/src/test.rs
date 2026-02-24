#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn setup_test() -> (Env, Address, GovernanceContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, GovernanceContract);
    let client = GovernanceContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    (env, admin, client)
}

#[test]
fn test_initialize() {
    let (_env, admin, client) = setup_test();
    client.initialize(&admin, &604800_u64, &1000_0000000_i128);
}

#[test]
fn test_create_proposal() {
    let (env, admin, client) = setup_test();
    client.initialize(&admin, &604800_u64, &1000_0000000_i128);

    let proposer = Address::generate(&env);
    let title = String::from_str(&env, "Update base rate");
    let description = String::from_str(&env, "Increase base rate from 5% to 6%");

    let id = client.create_proposal(&proposer, &title, &description, &0_u32);
    assert_eq!(id, 1);
}

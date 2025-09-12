#![cfg(test)]

use super::*;
use soroban_sdk::{vec, Env, String};
// use soroban_fixed_point_math::FixedPoint;

#[test]
fn test() {
    let current_ledger: u64 = 258723;
    let proposed_ledger = current_ledger.next_multiple_of(10);
    assert_eq!(proposed_ledger, 258730);
    // let env = Env::default();
    // let contract_id = env.register(Contract, ());
    // let client = ContractClient::new(&env, &contract_id);

    // let words = client.hello(&String::from_str(&env, "Dev"));
    // assert_eq!(
    //     words,
    //     vec![
    //         &env,
    //         String::from_str(&env, "Hello"),
    //         String::from_str(&env, "Dev"),
    //     ]
    // );
}

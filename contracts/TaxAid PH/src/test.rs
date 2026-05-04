#![cfg(test)]

use soroban_sdk::{Env, Address};
use crate::{TaxAid, Allocation};

#[test]
fn test_claim_success() {
    let env = Env::default();
    let contract = TaxAid;

    let admin = Address::random(&env);
    let user = Address::random(&env);

    contract.init(env.clone(), admin.clone());

    let list = vec![
        &env,
        Allocation { taxpayer: user.clone(), amount: 5000, claimed: false }
    ];

    contract.allocate_aid(env.clone(), list);
    contract.claim(env.clone(), user.clone());
}

#[test]
fn test_double_claim() {
    let env = Env::default();
    let contract = TaxAid;

    let admin = Address::random(&env);
    let user = Address::random(&env);

    contract.init(env.clone(), admin.clone());

    let list = vec![
        &env,
        Allocation { taxpayer: user.clone(), amount: 5000, claimed: false }
    ];

    contract.allocate_aid(env.clone(), list.clone());
    contract.claim(env.clone(), user.clone());
    contract.claim(env.clone(), user.clone());
}

#[test]
fn test_not_eligible() {
    let env = Env::default();
    let contract = TaxAid;

    let admin = Address::random(&env);
    let user = Address::random(&env);
    let other = Address::random(&env);

    contract.init(env.clone(), admin.clone());

    let list = vec![
        &env,
        Allocation { taxpayer: user.clone(), amount: 5000, claimed: false }
    ];

    contract.allocate_aid(env.clone(), list);
    contract.claim(env.clone(), other);
}

#[test]
fn test_state_update() {
    let env = Env::default();
    let contract = TaxAid;

    let admin = Address::random(&env);
    let user = Address::random(&env);

    contract.init(env.clone(), admin.clone());

    let list = vec![
        &env,
        Allocation { taxpayer: user.clone(), amount: 5000, claimed: false }
    ];

    contract.allocate_aid(env.clone(), list);
    contract.claim(env.clone(), user.clone());

    let updated = contract.get_allocations(env.clone());
    assert!(updated.get(0).unwrap().claimed);
}

#[test]
fn test_init() {
    let env = Env::default();
    let contract = TaxAid;

    let admin = Address::random(&env);
    contract.init(env.clone(), admin);
}
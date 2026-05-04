
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, Vec};

#[contract]
pub struct TaxAid;

#[contracttype]
#[derive(Clone)]
pub struct Allocation {
    pub taxpayer: Address,
    pub amount: i128,
    pub claimed: bool,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Allocations,
}

#[contractimpl]
impl TaxAid {

    // Initialize contract with government admin
    pub fn init(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    // Allocate aid to taxpayers
    pub fn allocate_aid(env: Env, allocations: Vec<Allocation>) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        // Store allocations on-chain
        env.storage().instance().set(&DataKey::Allocations, &allocations);
    }

    // Taxpayer claims subsidy
    pub fn claim(env: Env, user: Address) {
        user.require_auth();

        let mut list: Vec<Allocation> = env.storage().instance().get(&DataKey::Allocations).unwrap();

        for i in 0..list.len() {
            let mut a = list.get(i).unwrap();

            if a.taxpayer == user {
                if a.claimed {
                    panic!("Already claimed");
                }

                // Mark as claimed
                a.claimed = true;
                list.set(i, a);

                // In real version: transfer USDC/XLM here
                return;
            }
        }

        panic!("Not eligible");
    }

    // View allocations
    pub fn get_allocations(env: Env) -> Vec<Allocation> {
        env.storage().instance().get(&DataKey::Allocations).unwrap()
    }
}
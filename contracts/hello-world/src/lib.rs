#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, Env, Symbol, Map, Address};

#[contract]
pub struct CharityTracker;

#[contractimpl]
impl CharityTracker {

    // Key for storing total donations
    fn total_key() -> Symbol {
        symbol_short!("TOTAL")
    }

    // Donate function
    pub fn donate(env: Env, donor: Address, amount: i128) {
        donor.require_auth();

        let mut donations: Map<Address, i128> =
            env.storage().instance().get(&symbol_short!("DONATIONS"))
            .unwrap_or(Map::new(&env));

        let current = donations.get(donor.clone()).unwrap_or(0);
        donations.set(donor.clone(), current + amount);

        env.storage().instance().set(&symbol_short!("DONATIONS"), &donations);

        // Update total donations
        let total: i128 = env.storage().instance()
            .get(&Self::total_key())
            .unwrap_or(0);

        env.storage().instance().set(&Self::total_key(), &(total + amount));
    }

    // Get donation of a specific user
    pub fn get_donation(env: Env, donor: Address) -> i128 {
        let donations: Map<Address, i128> =
            env.storage().instance().get(&symbol_short!("DONATIONS"))
            .unwrap_or(Map::new(&env));

        donations.get(donor).unwrap_or(0)
    }

    // Get total donations
    pub fn get_total(env: Env) -> i128 {
        env.storage().instance()
            .get(&Self::total_key())
            .unwrap_or(0)
    }
}
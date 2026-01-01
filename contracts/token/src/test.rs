#![cfg(test)]

use super::*;
use soroban_sdk::{Address, Env, Symbol};

// Mock token contract to use in tests. Implements a minimal subset of the standard token
// interface: `initialize`, `mint`, `transfer`, `balance`.
#[contract]
pub struct MockToken;

#[contractimpl]
impl MockToken {
    pub fn initialize(_env: Env, _admin: Address) {
        // no-op for tests
    }

    pub fn mint(env: Env, to: Address, amount: i128) {
        let prev: i128 = env
            .storage()
            .instance()
            .get(&to)
            .unwrap_or(0);
        env.storage().instance().set(&to, &(prev + amount));
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        let from_prev: i128 = env.storage().instance().get(&from).unwrap_or(0);
        if from_prev < amount {
            panic!("insufficient funds");
        }
        env.storage().instance().set(&from, &(from_prev - amount));
        let to_prev: i128 = env.storage().instance().get(&to).unwrap_or(0);
        env.storage().instance().set(&to, &(to_prev + amount));
    }

    pub fn balance(env: Env, who: Address) -> i128 {
        env.storage().instance().get(&who).unwrap_or(0)
    }
}

#[test]
fn reward_flow_happy_path() {
    let env = Env::default();

    // Register mock token and the rewards contract
    let token_contract_id = env.register(MockToken, ());
    let rewards_contract_id = env.register(DesxRewardsContract, ());

    // Create clients
    let token_client = token::Client::new(&env, &token_contract_id);
    let rewards_client = DesxRewardsContractClient::new(&env, &rewards_contract_id);

    // Use the token contract id as admin address for simplicity
    let admin_addr = Address::from_contract_id(&env, &token_contract_id);
    let user_addr = Address::from_contract_id(&env, &rewards_contract_id); // use contract id as user address

    // Initialize both contracts
    token_client.initialize(&admin_addr);
    rewards_client.init(&admin_addr, &Address::from_contract_id(&env, &token_contract_id));

    // Mint tokens to the rewards contract (tesorería)
    let treasury_addr = Address::from_contract_id(&env, &rewards_contract_id);
    token_client.mint(&treasury_addr, &1000_i128);

    // Check initial balance
    let bal = token_client.balance(&treasury_addr);
    assert_eq!(bal, 1000_i128);

    // Admin rewards a user with 100 tokens
    // For authorization in tests we sign as admin by using the same address
    env.set_source_account(&admin_addr);
    rewards_client.reward_user(&admin_addr, &user_addr, &100_i128);

    // Check balances after reward
    let treasury_after = token_client.balance(&treasury_addr);
    let user_after = token_client.balance(&user_addr);
    assert_eq!(treasury_after, 900_i128);
    assert_eq!(user_after, 100_i128);
}

#[test]
#[should_panic]
fn reward_unauthorized_fails() {
    let env = Env::default();
    let token_contract_id = env.register(MockToken, ());
    let rewards_contract_id = env.register(DesxRewardsContract, ());

    let token_client = token::Client::new(&env, &token_contract_id);
    let rewards_client = DesxRewardsContractClient::new(&env, &rewards_contract_id);

    let admin_addr = Address::from_contract_id(&env, &token_contract_id);
    let other_addr = Address::from_contract_id(&env, &rewards_contract_id);

    token_client.initialize(&admin_addr);
    rewards_client.init(&admin_addr, &Address::from_contract_id(&env, &token_contract_id));

    // Mint small amount to treasury
    let treasury_addr = Address::from_contract_id(&env, &rewards_contract_id);
    token_client.mint(&treasury_addr, &50_i128);

    // Try to reward from a non-admin address (should panic either on require_auth or admin mismatch)
    env.set_source_account(&other_addr);
    rewards_client.reward_user(&other_addr, &other_addr, &10_i128);
}

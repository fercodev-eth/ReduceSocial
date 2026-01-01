#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Symbol, token};

#[contract]
pub struct DesxRewardsContract;

#[contractimpl]
impl DesxRewardsContract {
    // 1. Inicializar el contrato con la dirección del Token DESX y el Administrador
    pub fn init(env: Env, admin: Address, token_address: Address) {
        if env.storage().instance().has(&Symbol::new(&env, "admin")) {
            panic!("Ya inicializado");
        }
        env.storage().instance().set(&Symbol::new(&env, "admin"), &admin);
        env.storage().instance().set(&Symbol::new(&env, "token"), &token_address);
    }

    // 2. Función para reclamar recompensas (Solo ejecutable por el Admin)
    pub fn reward_user(env: Env, admin: Address, user: Address, amount: i128) {
        // Verificar que quien firma es el administrador de la App
        admin.require_auth();

        // Validaciones básicas
        if amount <= 0 {
            panic!("Cantidad inválida: debe ser mayor que 0");
        }

        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "admin"))
            .expect("Contrato no inicializado: admin faltante");
        if admin != stored_admin {
            panic!("No autorizado: el firmante no es el administrador");
        }

        // Obtener la dirección del token DESX
        let token_addr: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "token"))
            .expect("Contrato no inicializado: token faltante");
        let client = token::Client::new(&env, &token_addr);

        // Comprobar saldo antes de transferir (evita panics inesperados)
        let balance = client.balance(&env.current_contract_address());
        if balance < amount {
            panic!("Fondos insuficientes en la tesorería");
        }

        // Transferir tokens desde el contrato (Tesorería) al usuario
        client.transfer(&env.current_contract_address(), &user, &amount);
    }

    // 3. Consultar saldo del contrato (Tesorería)
    pub fn get_treasury_balance(env: Env) -> i128 {
        let token_addr: Address = env
            .storage()
            .instance()
            .get(&Symbol::new(&env, "token"))
            .expect("Contrato no inicializado: token faltante");
        let client = token::Client::new(&env, &token_addr);
        client.balance(&env.current_contract_address())
    }
}

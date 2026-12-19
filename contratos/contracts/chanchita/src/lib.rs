#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contract]
pub struct Chanchita;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Meta,
    Total,
    Aporte(Address),
}

#[contractimpl]
impl Chanchita {
    pub fn __constructor(env: Env, admin: Address, meta: i128) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Meta, &meta);
    }

    pub fn aportar(env: Env, miembro: Address, monto: i128) -> i128 {
        miembro.require_auth();

        let aporte_previo: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Aporte(miembro.clone()))
            .unwrap_or(0);
        let nuevo_aporte = aporte_previo + monto;
        env.storage()
            .instance()
            .set(&DataKey::Aporte(miembro), &nuevo_aporte);

        let total: i128 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        let nuevo_total = total + monto;
        env.storage().instance().set(&DataKey::Total, &nuevo_total);

        nuevo_total
    }

    pub fn aporte_de(env: Env, miembro: Address) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Aporte(miembro))
            .unwrap_or(0)
    }

    pub fn total(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::Total).unwrap_or(0)
    }

    pub fn cerrar(env: Env) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
    }
}

mod test;

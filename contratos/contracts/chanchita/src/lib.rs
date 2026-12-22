#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

#[contract]
pub struct Chanchita;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Meta,
    Total,
    Cerrada,
    Token,
    Aporte(Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    MontoInvalido = 1,
    Cerrada = 2,
    NoInicializada = 3,
    YaCerrada = 4,
    MetaNoAlcanzada = 5,
}

#[contractimpl]
impl Chanchita {
    pub fn __constructor(env: Env, admin: Address, token: Address, meta: i128) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Meta, &meta);
    }

    pub fn aportar(env: Env, miembro: Address, monto: i128) -> Result<i128, Error> {
        miembro.require_auth();

        if monto <= 0 {
            return Err(Error::MontoInvalido);
        }

        let cerrada: bool = env
            .storage()
            .instance()
            .get(&DataKey::Cerrada)
            .unwrap_or(false);
        if cerrada {
            return Err(Error::Cerrada);
        }

        let token: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(Error::NoInicializada)?;
        // El miembro ya hizo require_auth() arriba: esa autorizacion cubre
        // esta transferencia, que el contrato hace a su nombre dentro de
        // la misma invocacion.
        token::Client::new(&env, &token).transfer(
            &miembro,
            &env.current_contract_address(),
            &monto,
        );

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

        Ok(nuevo_total)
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

    pub fn cerrar(env: Env) -> Result<(), Error> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NoInicializada)?;
        admin.require_auth();

        let ya_cerrada: bool = env
            .storage()
            .instance()
            .get(&DataKey::Cerrada)
            .unwrap_or(false);
        if ya_cerrada {
            return Err(Error::YaCerrada);
        }

        env.storage().instance().set(&DataKey::Cerrada, &true);
        Ok(())
    }

    pub fn retirar(env: Env, beneficiario: Address) -> Result<i128, Error> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NoInicializada)?;
        admin.require_auth();

        let meta: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Meta)
            .ok_or(Error::NoInicializada)?;
        let total: i128 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        if total < meta {
            return Err(Error::MetaNoAlcanzada);
        }

        let token: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(Error::NoInicializada)?;
        let token_client = token::Client::new(&env, &token);
        let saldo = token_client.balance(&env.current_contract_address());
        token_client.transfer(&env.current_contract_address(), &beneficiario, &saldo);

        Ok(saldo)
    }
}

mod test;

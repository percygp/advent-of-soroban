#![no_std]
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, Env, String,
};

#[contract]
pub struct Ficha;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Saldo(Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    MontoInvalido = 1,
    SaldoInsuficiente = 2,
    NoInicializada = 3,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq)]
pub struct Mint {
    #[topic]
    pub to: Address,
    pub monto: i128,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq)]
pub struct Transfer {
    #[topic]
    pub from: Address,
    #[topic]
    pub to: Address,
    pub monto: i128,
}

#[contractimpl]
impl Ficha {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn mint(env: Env, to: Address, monto: i128) -> Result<(), Error> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NoInicializada)?;
        admin.require_auth();

        if monto <= 0 {
            return Err(Error::MontoInvalido);
        }

        let saldo = Self::balance(env.clone(), to.clone());
        let nuevo_saldo = saldo.checked_add(monto).ok_or(Error::MontoInvalido)?;
        env.storage()
            .instance()
            .set(&DataKey::Saldo(to.clone()), &nuevo_saldo);

        Mint { to, monto }.publish(&env);

        Ok(())
    }

    pub fn balance(env: Env, id: Address) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Saldo(id))
            .unwrap_or(0)
    }

    pub fn transfer(env: Env, from: Address, to: Address, monto: i128) -> Result<(), Error> {
        from.require_auth();

        if monto <= 0 {
            return Err(Error::MontoInvalido);
        }

        let saldo_from = Self::balance(env.clone(), from.clone());

        // Transferirse a uno mismo no mueve nada: solo valida que el saldo
        // alcance, para no dejar que el "monto" cambie la lectura del saldo
        // (restar y sumar la misma clave dos veces se pisaria entre si).
        if from == to {
            if saldo_from < monto {
                return Err(Error::SaldoInsuficiente);
            }
            Transfer { from, to, monto }.publish(&env);
            return Ok(());
        }

        let nuevo_saldo_from = saldo_from
            .checked_sub(monto)
            .ok_or(Error::SaldoInsuficiente)?;
        if nuevo_saldo_from < 0 {
            return Err(Error::SaldoInsuficiente);
        }

        let saldo_to = Self::balance(env.clone(), to.clone());
        let nuevo_saldo_to = saldo_to.checked_add(monto).ok_or(Error::MontoInvalido)?;

        env.storage()
            .instance()
            .set(&DataKey::Saldo(from.clone()), &nuevo_saldo_from);
        env.storage()
            .instance()
            .set(&DataKey::Saldo(to.clone()), &nuevo_saldo_to);

        Transfer { from, to, monto }.publish(&env);

        Ok(())
    }

    pub fn decimals() -> u32 {
        7
    }

    pub fn name(env: Env) -> String {
        String::from_str(&env, "Ficha")
    }

    pub fn symbol(env: Env) -> String {
        String::from_str(&env, "FICHA")
    }
}

mod test;

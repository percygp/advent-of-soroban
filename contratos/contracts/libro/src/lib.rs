#![no_std]
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, symbol_short, vec, Address, Env, String,
    Symbol, Vec,
};

#[contract]
pub struct Libro;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Firma {
    pub autor: Address,
    pub mensaje: String,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Total,
    Firma(u32),
}

#[contractevent]
#[derive(Clone, Debug, PartialEq)]
pub struct FirmaNueva {
    #[topic]
    pub autor: Address,
    pub id: u32,
    pub longitud_mensaje: u32,
}

const DIA_EN_LEDGERS: u32 = 17_280;
const TTL_UMBRAL: u32 = DIA_EN_LEDGERS;
const TTL_EXTENDER_A: u32 = 30 * DIA_EN_LEDGERS;

#[contractimpl]
impl Libro {
    pub fn hola(env: Env, nombre: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Hola"), nombre]
    }

    pub fn version() -> Symbol {
        symbol_short!("v1")
    }

    pub fn contar_letras(texto: String) -> u32 {
        texto.len()
    }

    pub fn es_mensaje_valido(texto: String) -> bool {
        let longitud = texto.len();
        longitud >= 1 && longitud <= 140
    }

    pub fn previsualizar(autor: Address, mensaje: String) -> Firma {
        Firma { autor, mensaje }
    }

    pub fn firmar(env: Env, autor: Address, mensaje: String) -> u32 {
        autor.require_auth();

        if !Self::es_mensaje_valido(mensaje.clone()) {
            panic!("mensaje invalido: debe tener entre 1 y 140 caracteres");
        }

        let id: u32 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        let longitud_mensaje = mensaje.len();

        env.storage().persistent().set(
            &DataKey::Firma(id),
            &Firma {
                autor: autor.clone(),
                mensaje,
            },
        );
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Firma(id), TTL_UMBRAL, TTL_EXTENDER_A);

        env.storage().instance().set(&DataKey::Total, &(id + 1));
        env.storage()
            .instance()
            .extend_ttl(TTL_UMBRAL, TTL_EXTENDER_A);

        FirmaNueva {
            autor,
            id,
            longitud_mensaje,
        }
        .publish(&env);

        id
    }

    pub fn leer(env: Env, id: u32) -> Option<Firma> {
        env.storage().persistent().get(&DataKey::Firma(id))
    }

    pub fn total(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Total).unwrap_or(0)
    }

    pub fn ultimas(env: Env, n: u32) -> Vec<Firma> {
        let total: u32 = env.storage().instance().get(&DataKey::Total).unwrap_or(0);
        let desde = total.saturating_sub(n);
        let mut resultado = Vec::new(&env);
        let mut i = total;
        while i > desde {
            i -= 1;
            if let Some(firma) = env.storage().persistent().get(&DataKey::Firma(i)) {
                resultado.push_back(firma);
            }
        }
        resultado
    }
}

mod test;

#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, vec, Address, Env, String, Symbol, Vec,
};

#[contract]
pub struct Libro;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Firma {
    pub autor: Address,
    pub mensaje: String,
}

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
}

mod test;

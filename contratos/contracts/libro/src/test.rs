#![cfg(test)]

use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{symbol_short, vec, Address, Env, String};

#[test]
fn test() {
    let env = Env::default();
    let contract_id = env.register(Libro, ());
    let client = LibroClient::new(&env, &contract_id);

    let palabras = client.hola(&String::from_str(&env, "Dev"));
    assert_eq!(
        palabras,
        vec![
            &env,
            String::from_str(&env, "Hola"),
            String::from_str(&env, "Dev"),
        ]
    );
}

#[test]
fn funciones_publicas() {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    assert_eq!(client.version(), symbol_short!("v1"));
    assert_eq!(client.contar_letras(&String::from_str(&env, "hola")), 4);
}

#[test]
fn valida_mensajes_en_los_limites() {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);

    let texto_140 = [b'a'; 140];
    let texto_140 = core::str::from_utf8(&texto_140).unwrap();
    let texto_141 = [b'a'; 141];
    let texto_141 = core::str::from_utf8(&texto_141).unwrap();

    assert!(!client.es_mensaje_valido(&String::from_str(&env, "")));
    assert!(client.es_mensaje_valido(&String::from_str(&env, "a")));
    assert!(client.es_mensaje_valido(&String::from_str(&env, texto_140)));
    assert!(!client.es_mensaje_valido(&String::from_str(&env, texto_141)));
}

#[test]
fn previsualiza_una_firma_completa() {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);

    let autor = Address::generate(&env);
    let mensaje = String::from_str(&env, "Hola a todos");
    let firma = client.previsualizar(&autor, &mensaje);

    assert_eq!(firma, Firma { autor, mensaje });
}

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

#[test]
fn firma_lee_y_cuenta_firmas() {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);

    let autor = Address::generate(&env);
    let m1 = String::from_str(&env, "Primera firma");
    let m2 = String::from_str(&env, "Segunda firma");

    let id1 = client.firmar(&autor, &m1);
    let id2 = client.firmar(&autor, &m2);

    assert_eq!(id1, 0);
    assert_eq!(id2, 1);
    assert_eq!(client.total(), 2);
    assert_eq!(
        client.leer(&id1),
        Some(Firma {
            autor: autor.clone(),
            mensaje: m1
        })
    );
    assert_eq!(
        client.leer(&id2),
        Some(Firma {
            autor: autor.clone(),
            mensaje: m2
        })
    );
}

#[test]
fn leer_un_id_inexistente_devuelve_none() {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);

    assert_eq!(client.leer(&99), None);
}

#[test]
#[should_panic(expected = "mensaje invalido")]
fn firmar_rechaza_mensajes_invalidos() {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    let autor = Address::generate(&env);

    client.firmar(&autor, &String::from_str(&env, ""));
}

#[test]
fn ultimas_devuelve_las_mas_recientes_en_orden() {
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    let autor = Address::generate(&env);

    for texto in ["m0", "m1", "m2", "m3", "m4"] {
        client.firmar(&autor, &String::from_str(&env, texto));
    }

    let ultimas = client.ultimas(&2);
    assert_eq!(ultimas.len(), 2);
    assert_eq!(ultimas.get(0).unwrap().mensaje, String::from_str(&env, "m4"));
    assert_eq!(ultimas.get(1).unwrap().mensaje, String::from_str(&env, "m3"));
}

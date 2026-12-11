#![cfg(test)]

use super::*;
use soroban_sdk::{vec, Env, String};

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

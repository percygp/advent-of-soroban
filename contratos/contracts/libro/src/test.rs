#![cfg(test)]

use super::*;
use soroban_sdk::testutils::{Address as _, Events as _};
use soroban_sdk::{symbol_short, vec, Address, Env, Event, String};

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
    env.mock_all_auths();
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
    env.mock_all_auths();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    let autor = Address::generate(&env);

    client.firmar(&autor, &String::from_str(&env, ""));
}

#[test]
fn ultimas_devuelve_las_mas_recientes_en_orden() {
    let env = Env::default();
    env.mock_all_auths();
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

fn setup() -> (Env, LibroClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    (env, client)
}

#[test]
fn total_despues_de_tres_firmas() {
    let (env, client) = setup();
    let ana = Address::generate(&env);

    client.firmar(&ana, &String::from_str(&env, "uno"));
    client.firmar(&ana, &String::from_str(&env, "dos"));
    client.firmar(&ana, &String::from_str(&env, "tres"));

    assert_eq!(client.total(), 3);
}

#[test]
fn guarda_firmas_de_autores_distintos_correctamente() {
    let (env, client) = setup();
    let ana = Address::generate(&env);
    let beto = Address::generate(&env);

    let id_ana = client.firmar(&ana, &String::from_str(&env, "Firma de Ana"));
    let id_beto = client.firmar(&beto, &String::from_str(&env, "Firma de Beto"));

    assert_eq!(client.leer(&id_ana).unwrap().autor, ana);
    assert_eq!(client.leer(&id_beto).unwrap().autor, beto);
}

#[test]
fn mide_el_costo_de_firmar_y_ultimas() {
    let (env, client) = setup();
    let autor = Address::generate(&env);
    let mut budget = env.cost_estimate().budget();

    // Costo de UNA sola firma, con el libro vacio.
    client.firmar(&autor, &String::from_str(&env, "firma de prueba"));
    budget.print();
    budget.reset_tracker();

    // Deja 49 firmas mas guardadas (total 50), sin medir su costo individual.
    for _ in 0..49u32 {
        client.firmar(&autor, &String::from_str(&env, "firma de prueba"));
    }
    budget.reset_tracker();

    // Costo de UNA firma, ahora con 50 firmas previas ya guardadas.
    client.firmar(&autor, &String::from_str(&env, "firma de prueba"));
    budget.print();
    budget.reset_tracker();

    // Costo de ultimas(10) con 51 firmas guardadas.
    client.ultimas(&10);
    budget.print();
    budget.reset_tracker();

    // Costo de ultimas(50) con 51 firmas guardadas.
    client.ultimas(&50);
    budget.print();
}

#[test]
#[should_panic]
fn nadie_puede_firmar_a_nombre_de_otro_sin_su_autorizacion() {
    // Sin mock_all_auths(): nadie autorizo nada, asi que require_auth()
    // dentro de firmar() tiene que hacer panic.
    let env = Env::default();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    let autor = Address::generate(&env);

    client.firmar(&autor, &String::from_str(&env, "firma falsa"));
}

#[test]
fn emite_evento_al_firmar() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    let autor = Address::generate(&env);

    client.firmar(&autor, &String::from_str(&env, "hola"));

    assert_eq!(env.events().all().events().len(), 1);
}

#[test]
fn el_evento_lleva_autor_id_y_longitud_del_mensaje() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Libro, ());
    let client = LibroClient::new(&env, &id);
    let autor = Address::generate(&env);

    let evento_esperado = FirmaNueva {
        autor: autor.clone(),
        id: 0,
        longitud_mensaje: 4,
    };

    client.firmar(&autor, &String::from_str(&env, "hola"));

    assert_eq!(
        env.events().all().filter_by_contract(&id),
        [evento_esperado.to_xdr(&env, &id)]
    );
}

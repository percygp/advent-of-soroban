#![cfg(test)]

use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Env;

fn setup() -> (Env, ChanchitaClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let contract_id = env.register(Chanchita, (admin.clone(), 1_000_i128));
    let client = ChanchitaClient::new(&env, &contract_id);
    (env, client, admin)
}

#[test]
fn aportar_acumula_por_miembro_y_en_el_total() {
    let (env, client, _admin) = setup();
    let miembro = Address::generate(&env);

    client.aportar(&miembro, &300);
    client.aportar(&miembro, &150);

    assert_eq!(client.aporte_de(&miembro), 450);
    assert_eq!(client.total(), 450);
}

#[test]
fn el_total_suma_los_aportes_de_varios_miembros() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    let luis = Address::generate(&env);

    client.aportar(&ana, &300);
    client.aportar(&luis, &200);

    assert_eq!(client.aporte_de(&ana), 300);
    assert_eq!(client.aporte_de(&luis), 200);
    assert_eq!(client.total(), 500);
}

#[test]
fn aportar_queda_autorizado_especificamente_por_el_miembro() {
    let (env, client, _admin) = setup();
    let miembro = Address::generate(&env);

    client.aportar(&miembro, &100);

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, miembro);
}

#[test]
fn cerrar_queda_autorizado_especificamente_por_el_admin() {
    let (env, client, admin) = setup();

    client.cerrar();

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, admin);
}

#[test]
#[should_panic]
fn aportar_a_nombre_de_otro_sin_su_autorizacion_falla() {
    // Sin mock_all_auths(): nadie autoriza nada, así que require_auth()
    // dentro de aportar() tiene que hacer panic.
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register(Chanchita, (admin, 1_000_i128));
    let client = ChanchitaClient::new(&env, &contract_id);
    let miembro = Address::generate(&env);

    client.aportar(&miembro, &100);
}

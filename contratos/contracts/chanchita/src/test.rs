#![cfg(test)]

use super::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Env;

mod ficha_contrato {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/ficha.wasm");
}

fn setup() -> (Env, ChanchitaClient<'static>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token = sac.address();
    let contract_id = env.register(Chanchita, (admin.clone(), token.clone(), 1_000_i128));
    let client = ChanchitaClient::new(&env, &contract_id);
    (env, client, admin, token)
}

fn dar_saldo(env: &Env, token: &Address, a_quien: &Address, monto: i128) {
    token::StellarAssetClient::new(env, token).mint(a_quien, &monto);
}

#[test]
fn aportar_acumula_por_miembro_y_en_el_total() {
    let (env, client, _admin, token) = setup();
    let miembro = Address::generate(&env);
    dar_saldo(&env, &token, &miembro, 1_000);

    client.aportar(&miembro, &300);
    client.aportar(&miembro, &150);

    assert_eq!(client.aporte_de(&miembro), 450);
    assert_eq!(client.total(), 450);
}

#[test]
fn el_total_suma_los_aportes_de_varios_miembros() {
    let (env, client, _admin, token) = setup();
    let ana = Address::generate(&env);
    let luis = Address::generate(&env);
    dar_saldo(&env, &token, &ana, 1_000);
    dar_saldo(&env, &token, &luis, 1_000);

    client.aportar(&ana, &300);
    client.aportar(&luis, &200);

    assert_eq!(client.aporte_de(&ana), 300);
    assert_eq!(client.aporte_de(&luis), 200);
    assert_eq!(client.total(), 500);
}

#[test]
fn aportar_transfiere_los_tokens_del_miembro_al_contrato() {
    let (env, client, _admin, token) = setup();
    let ana = Address::generate(&env);
    dar_saldo(&env, &token, &ana, 1_000);
    let token_client = token::Client::new(&env, &token);

    client.aportar(&ana, &300);

    assert_eq!(token_client.balance(&ana), 700);
    assert_eq!(token_client.balance(&client.address), 300);
}

#[test]
fn aportar_queda_autorizado_especificamente_por_el_miembro() {
    let (env, client, _admin, token) = setup();
    let miembro = Address::generate(&env);
    dar_saldo(&env, &token, &miembro, 1_000);

    client.aportar(&miembro, &100);

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, miembro);
}

#[test]
fn cerrar_queda_autorizado_especificamente_por_el_admin() {
    let (env, client, admin, _token) = setup();

    client.cerrar();

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, admin);
}

#[test]
#[should_panic]
fn aportar_a_nombre_de_otro_sin_su_autorizacion_falla() {
    // Sin mock_all_auths(): nadie autoriza nada, asi que require_auth()
    // dentro de aportar() tiene que hacer panic (antes de llegar siquiera
    // a intentar mover tokens).
    let env = Env::default();
    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let contract_id = env.register(Chanchita, (admin, sac.address(), 1_000_i128));
    let client = ChanchitaClient::new(&env, &contract_id);
    let miembro = Address::generate(&env);

    client.aportar(&miembro, &100);
}

#[test]
fn rechaza_montos_invalidos() {
    let (env, client, _admin, _token) = setup();
    let ana = Address::generate(&env);

    assert_eq!(client.try_aportar(&ana, &0), Err(Ok(Error::MontoInvalido)));
    assert_eq!(
        client.try_aportar(&ana, &-50),
        Err(Ok(Error::MontoInvalido))
    );
}

#[test]
fn rechaza_aportes_a_una_chanchita_cerrada() {
    let (env, client, _admin, _token) = setup();
    let ana = Address::generate(&env);

    client.cerrar();

    assert_eq!(client.try_aportar(&ana, &100), Err(Ok(Error::Cerrada)));
}

#[test]
fn rechaza_cerrar_una_chanchita_ya_cerrada() {
    let (_env, client, _admin, _token) = setup();

    client.cerrar();

    assert_eq!(client.try_cerrar(), Err(Ok(Error::YaCerrada)));
}

#[test]
fn cerrar_sin_admin_inicializado_falla_con_error_tipado() {
    let (env, client, _admin, _token) = setup();

    // Simula un libro de contabilidad corrupto/incompleto: nunca deberia
    // pasar con __constructor, pero cerrar() igual debe fallar con un
    // error tipado en vez de panic!/unwrap() si la clave Admin no esta.
    env.as_contract(&client.address, || {
        env.storage().instance().remove(&DataKey::Admin);
    });

    assert_eq!(client.try_cerrar(), Err(Ok(Error::NoInicializada)));
}

#[test]
fn retirar_falla_si_no_se_alcanzo_la_meta() {
    let (env, client, _admin, token) = setup();
    let ana = Address::generate(&env);
    let beneficiario = Address::generate(&env);
    dar_saldo(&env, &token, &ana, 1_000);

    client.aportar(&ana, &300); // meta es 1_000, no llega

    assert_eq!(
        client.try_retirar(&beneficiario),
        Err(Ok(Error::MetaNoAlcanzada))
    );
}

#[test]
fn retirar_queda_autorizado_especificamente_por_el_admin() {
    let (env, client, admin, token) = setup();
    let ana = Address::generate(&env);
    let beneficiario = Address::generate(&env);
    dar_saldo(&env, &token, &ana, 1_000);
    client.aportar(&ana, &1_000);

    client.retirar(&beneficiario);

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, admin);
}

#[test]
fn retirar_transfiere_todo_el_saldo_del_contrato_al_beneficiario() {
    let (env, client, _admin, token) = setup();
    let ana = Address::generate(&env);
    let luis = Address::generate(&env);
    let beneficiario = Address::generate(&env);
    dar_saldo(&env, &token, &ana, 1_000);
    dar_saldo(&env, &token, &luis, 1_000);
    let token_client = token::Client::new(&env, &token);

    client.aportar(&ana, &600);
    client.aportar(&luis, &400); // total 1_000, alcanza la meta

    let retirado = client.retirar(&beneficiario);

    assert_eq!(retirado, 1_000);
    assert_eq!(token_client.balance(&client.address), 0);
    assert_eq!(token_client.balance(&beneficiario), 1_000);
}

#[test]
fn funciona_igual_con_el_token_ficha_del_dia_17_que_con_un_sac() {
    // Demuestra que chanchita no esta acoplada al Stellar Asset Contract:
    // cualquier token que respete la interfaz SEP-41 (balance/transfer)
    // sirve igual, incluyendo nuestro propio contrato "ficha".
    let env = Env::default();
    env.mock_all_auths();

    let admin_chanchita = Address::generate(&env);
    let admin_ficha = Address::generate(&env);
    let ficha_id = env.register(ficha_contrato::WASM, (admin_ficha.clone(),));
    let ficha_client = ficha_contrato::Client::new(&env, &ficha_id);

    let contract_id = env.register(
        Chanchita,
        (admin_chanchita, ficha_id.clone(), 1_000_i128),
    );
    let client = ChanchitaClient::new(&env, &contract_id);

    let ana = Address::generate(&env);
    ficha_client.mint(&ana, &1_000);

    client.aportar(&ana, &1_000);

    assert_eq!(ficha_client.balance(&ana), 0);
    assert_eq!(ficha_client.balance(&client.address), 1_000);
    assert_eq!(client.total(), 1_000);
}

#![cfg(test)]

use super::*;
use soroban_sdk::testutils::{Address as _, Events as _};
use soroban_sdk::{Env, Event};

fn setup() -> (Env, FichaClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let contract_id = env.register(Ficha, (admin.clone(),));
    let client = FichaClient::new(&env, &contract_id);
    (env, client, admin)
}

#[test]
fn mint_aumenta_el_saldo_del_destinatario() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);

    client.mint(&ana, &1_000);

    assert_eq!(client.balance(&ana), 1_000);
}

#[test]
#[should_panic]
fn solo_el_admin_puede_emitir() {
    // Sin mock_all_auths(): nadie autorizo nada, asi que require_auth()
    // dentro de mint() tiene que hacer panic.
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register(Ficha, (admin,));
    let client = FichaClient::new(&env, &contract_id);
    let ana = Address::generate(&env);

    client.mint(&ana, &1_000);
}

#[test]
fn transfer_mueve_saldo_entre_cuentas() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    let beto = Address::generate(&env);

    client.mint(&ana, &1_000);
    client.transfer(&ana, &beto, &300);

    assert_eq!(client.balance(&ana), 700);
    assert_eq!(client.balance(&beto), 300);
}

#[test]
fn transfer_rechaza_saldo_insuficiente() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    let beto = Address::generate(&env);

    client.mint(&ana, &100);

    assert_eq!(
        client.try_transfer(&ana, &beto, &200),
        Err(Ok(Error::SaldoInsuficiente))
    );
}

#[test]
fn transfer_rechaza_montos_invalidos() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    let beto = Address::generate(&env);

    client.mint(&ana, &100);

    assert_eq!(
        client.try_transfer(&ana, &beto, &0),
        Err(Ok(Error::MontoInvalido))
    );
    assert_eq!(
        client.try_transfer(&ana, &beto, &-50),
        Err(Ok(Error::MontoInvalido))
    );
}

#[test]
fn mint_rechaza_montos_invalidos() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);

    assert_eq!(client.try_mint(&ana, &0), Err(Ok(Error::MontoInvalido)));
}

#[test]
fn transferencia_a_uno_mismo_no_cambia_el_saldo() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);

    client.mint(&ana, &1_000);
    client.transfer(&ana, &ana, &400);

    assert_eq!(client.balance(&ana), 1_000);
}

#[test]
fn decimals_name_y_symbol() {
    let (env, client, _admin) = setup();

    assert_eq!(client.decimals(), 7);
    assert_eq!(client.name(), String::from_str(&env, "Ficha"));
    assert_eq!(client.symbol(), String::from_str(&env, "FICHA"));
}

#[test]
fn mint_y_transfer_emiten_eventos_con_el_contenido_correcto() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    let beto = Address::generate(&env);

    client.mint(&ana, &1_000);
    let evento_mint = Mint {
        to: ana.clone(),
        monto: 1_000,
    };
    assert_eq!(
        env.events().all().filter_by_contract(&client.address),
        [evento_mint.to_xdr(&env, &client.address)]
    );

    client.transfer(&ana, &beto, &300);
    let evento_transfer = Transfer {
        from: ana,
        to: beto,
        monto: 300,
    };
    assert_eq!(
        env.events().all().filter_by_contract(&client.address),
        [evento_transfer.to_xdr(&env, &client.address)]
    );
}

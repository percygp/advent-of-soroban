# Soroban Project

## Project Structure

This repository uses the recommended structure for a Soroban project:

```text
.
├── contracts
│   ├── libro
│   │   ├── src
│   │   │   ├── lib.rs
│   │   │   └── test.rs
│   │   └── Cargo.toml
│   ├── chanchita
│   │   ├── src
│   │   │   ├── lib.rs
│   │   │   └── test.rs
│   │   └── Cargo.toml
│   └── ficha
│       ├── src
│       │   ├── lib.rs
│       │   └── test.rs
│       └── Cargo.toml
├── Cargo.toml
└── README.md
```

- New Soroban contracts can be put in `contracts`, each in their own directory. Ya hay `libro`, `chanchita` (desde el día 15) y `ficha` (desde el día 17).
- Contracts should have their own `Cargo.toml` files that rely on the top-level `Cargo.toml` workspace for their dependencies.
- Frontend libraries can be added to the top-level directory as well.

## Contrato `libro`

### Interfaz pública compilada

`stellar contract info interface --wasm target/wasm32v1-none/release/libro.wasm` lee el binario `.wasm` ya compilado (no el código fuente) y muestra exactamente qué quedó expuesto a la red:

```rust
#[soroban_sdk::contractargs(name = "Args")]
#[soroban_sdk::contractclient(name = "Client")]
pub trait Contract {
    fn hola(
        env: soroban_sdk::Env,
        nombre: soroban_sdk::String,
    ) -> soroban_sdk::Vec<soroban_sdk::String>;
    fn version(env: soroban_sdk::Env) -> soroban_sdk::Symbol;
    fn contar_letras(env: soroban_sdk::Env, texto: soroban_sdk::String) -> u32;
    fn previsualizar(
        env: soroban_sdk::Env,
        autor: soroban_sdk::Address,
        mensaje: soroban_sdk::String,
    ) -> Firma;
    fn es_mensaje_valido(env: soroban_sdk::Env, texto: soroban_sdk::String) -> bool;
    fn firmar(
        env: soroban_sdk::Env,
        autor: soroban_sdk::Address,
        mensaje: soroban_sdk::String,
    ) -> u32;
    fn leer(env: soroban_sdk::Env, id: u32) -> Option<Firma>;
    fn total(env: soroban_sdk::Env) -> u32;
    fn ultimas(env: soroban_sdk::Env, n: u32) -> soroban_sdk::Vec<Firma>;
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Firma {
    pub autor: soroban_sdk::Address,
    pub mensaje: soroban_sdk::String,
}
```

- Nueve funciones exportadas: `hola`, `version`, `contar_letras`, `previsualizar`, `es_mensaje_valido`, `firmar`, `leer`, `total`, `ultimas`.
- `nombre`/`texto`/`mensaje: soroban_sdk::String` — el `String` propio del SDK, no el `std::String` de la Semana 1 (el contrato es `no_std`).
- `version` devuelve `soroban_sdk::Symbol`, el tipo de "etiqueta corta y barata" (hasta 32 caracteres) que usamos con `symbol_short!("v1")`.
- `previsualizar`/`leer`/`ultimas` usan `Firma`, nuestro propio tipo marcado con `#[contracttype]` — la interfaz lo documenta aparte, con sus propios campos (`autor: Address`, `mensaje: String`).
- `leer` devuelve `Option<Firma>` — `None` si el id no existe, el mismo patrón `Option` de la Semana 1 (día 5), ahora cruzando la frontera de la red.
- Dato curioso: aunque escribí `version()` y `contar_letras(texto)` **sin** el parámetro `env` en el código Rust (porque mi lógica no lo necesita), la interfaz compilada **sí** muestra `env: soroban_sdk::Env` como primer argumento en todas las funciones. Esto es el SDK documentando que toda invocación necesita un `Env` para cruzar hacia el host — es parte del protocolo de llamada, no de la lógica que yo escribí; el cliente/CLI lo inyecta solo.

### Tamaño del `.wasm`

```
Wasm File: target\wasm32v1-none\release\libro.wasm (3265 bytes)
Wasm Hash: 811213d0962edad36e0c9688c01e3ffcc12e4efc153fa87f7ab06fc782a80863
Exported Functions: 9 found
  • contar_letras
  • es_mensaje_valido
  • firmar
  • hola
  • leer
  • previsualizar
  • total
  • ultimas
  • version
```

Subió de 1289 a 3265 bytes al agregar las 4 funciones que tocan almacenamiento (`firmar`, `leer`, `total`, `ultimas`) — leer/escribir en `env.storage()` y recorrer un `Vec` trae más código que las funciones puramente aritméticas de antes. Sigue siendo chico porque `no_std` no arrastra runtime, y los tests (`test.rs`) no entran al binario gracias a `#[cfg(test)]` (ver Semana 1, día 1).

## Almacenamiento y renta (TTL) — día 10

`firmar` guarda cada `Firma` en `env.storage().persistent()` bajo la clave `DataKey::Firma(id)`, y el contador `DataKey::Total` en `env.storage().instance()`. Después de cada escritura, extiendo el TTL de ambos con:

```rust
const DIA_EN_LEDGERS: u32 = 17_280;       // ~1 día, a 5s por ledger
const TTL_UMBRAL: u32 = DIA_EN_LEDGERS;          // extender si falta menos de 1 día
const TTL_EXTENDER_A: u32 = 30 * DIA_EN_LEDGERS; // al extender, llevarlo a 30 días
```

- **`extend_ttl(umbral, extender_a)`**: si el TTL restante de la entrada es menor que `umbral`, la red lo empuja hasta `extender_a` ledgers desde ahora; si todavía le queda más que el umbral, no hace nada (evita pagar por extender algo que ya tiene margen de sobra).
- Elegí 1 día de umbral y 30 días de extensión: cada firma se mantiene activa sin que nadie tenga que tocarla por casi un mes después de la última vez que se escribió o leyó cerca de vencer.
- **Costo**: cada `extend_ttl` es una operación con costo en la transacción (cómputo + el "alquiler" del espacio por el tiempo extendido) — más días de extensión, más caro por escritura, pero menos frecuencia de necesitar restaurar. Es un trade-off explícito entre pagar seguido poco vs. pagar menos seguido más.
- **Qué pasa si una firma se archiva** (nadie extendió su TTL antes de que llegue a 0): la entrada sale del estado activo del ledger. `leer(id)` para esa firma ya no la encuentra con un simple `.get()` — hace falta una operación explícita de **restauración** (`stellar contract restore` o su equivalente en el cliente) antes de poder volver a leerla o escribirla; mientras tanto, para la red es como si no existiera, aunque sus bytes archivados siguen recuperables.

## Costo medido (`env.cost_estimate().budget()`) — día 11

Medí el presupuesto de CPU/memoria de forma aislada (`budget.reset_tracker()` antes de cada operación, para que cada número sea el costo de esa sola llamada, no un acumulado):

| Operación | CPU (insns) | Memoria (bytes) |
|---|---|---|
| `firmar` con el libro vacío (0 firmas previas) | 63,838 | 27,174 |
| `firmar` con 50 firmas previas ya guardadas | 114,577 | 44,874 |
| `ultimas(10)` con 51 firmas guardadas | 321,389 | 149,456 |
| `ultimas(50)` con 51 firmas guardadas | 1,707,274 | 729,796 |

**¿Crece el costo de `firmar` con la cantidad de firmas?** Sí, pero no mucho: subió de ~64k a ~115k instrucciones (~1.8×) al pasar de 0 a 50 firmas previas. `firmar` siempre escribe en **una sola** clave nueva (`DataKey::Firma(id)`, un id que nunca se repite) más el contador `Total`, así que no debería depender del tamaño del libro — la diferencia probablemente viene de que, a partir de la segunda firma, `.get(&DataKey::Total)` ya encuentra un valor existente que hay que deserializar, mientras que en la primera llamada esa clave no existía todavía.

**¿Y el de `ultimas`?** Ahí sí, y mucho más claro: `ultimas(10)` costó 321k instrucciones y `ultimas(50)` costó 1.71M — casi exactamente 5× más al pedir 5× más elementos (10 → 50). Tiene sentido: `ultimas(n)` hace `n` lecturas individuales de `persistent()`, una por cada id, así que su costo escala linealmente con `n`. Esto es justo el tipo de patrón que hay que vigilar en un contrato real: una función que parece "barata" en la firma puede volverse cara si se le permite pedir un `n` sin límite — valdría la pena ponerle un tope máximo a `ultimas` en una versión de producción.

## Eventos — día 12

Cada `firmar` exitoso emite un evento `FirmaNueva`:

```rust
#[contractevent]
#[derive(Clone, Debug, PartialEq)]
pub struct FirmaNueva {
    #[topic]
    pub autor: Address,
    pub id: u32,
    pub longitud_mensaje: u32,
}
```

- **`autor` es `#[topic]`**: es el campo por el que una dApp filtraría. Para responder "todas las firmas de Ana", el RPC (`getEvents`) se consulta pasando `autor = Ana` como tema — no hace falta descargar todos los eventos del contrato y filtrar en el cliente, el filtrado lo hace el RPC del lado del servidor.
- **`id` y `longitud_mensaje` son contenido, no temas**: sirven para que quien escucha el evento sepa *qué pasó* (qué id se asignó, cuán largo fue el mensaje) sin tener que volver a invocar `leer(id)` — pero no se puede filtrar por ellos directamente desde el RPC.

**¿Por qué `longitud_mensaje` y no el mensaje completo?** Cada byte que va dentro de un evento se paga, igual que el storage — la diferencia es que el evento es efímero (el RPC solo lo guarda ~7 días, no vive en el ledger). Dos diseños posibles:

- **Solo la longitud** (lo que hice): el evento es barato y constante en tamaño sin importar qué tan largo sea el mensaje (el campo es un `u32`, siempre 4 bytes). Quien necesite el mensaje real llama `leer(id)`, pagando ese costo solo si realmente lo necesita.
- **El mensaje completo dentro del evento**: más caro por evento (escala con el tamaño del mensaje, hasta 140 bytes), pero un indexador puede armar el historial completo **solo escuchando eventos**, sin tener que invocar `leer` por cada firma — útil si se espera que casi todo el mundo necesite ver el mensaje, y el costo extra por evento es aceptable frente a evitar N llamadas de lectura separadas.

Elegí la versión liviana porque, igual que con `ultimas(n)` en la medición de costo de arriba, prefiero que el costo por escritura se mantenga predecible y no dependa del contenido que decida mandar quien firma.

## Despliegue en testnet — día 14

Contrato `libro` desplegado en Stellar testnet:

- **ID del contrato**: `CCY46VX7TXZA4ASCSKFJS3KTJ5UZ467IDSAA4UCQAPIUFSZJ5LOIX3UX`
- **Stellar Lab**: https://lab.stellar.org/r/testnet/contract/CCY46VX7TXZA4ASCSKFJS3KTJ5UZ467IDSAA4UCQAPIUFSZJ5LOIX3UX
- **Transacción de despliegue**: https://stellar.expert/explorer/testnet/tx/eb341b312c7cdeba3493fa8c2d0e916b70b75738422a335370cc24d2f53745e2
- **Transacción de firma** (`firmar`, autor `yo`, mensaje "Hola desde testnet", asignó `id: 0`): https://stellar.expert/explorer/testnet/tx/8e8591b7f6f5e3977236dcda5fbc0e57994c8326071d01dec58af4f51f203e45 — el propio CLI mostró el evento `FirmaNueva` emitido al confirmar la transacción.
- **Lectura** (`leer --id 0`, simulada con `--send=no`, sin gastar nada): devolvió `{"autor":"G...","mensaje":"Hola desde testnet"}`.

La identidad `yo` se creó con `stellar keys generate yo --network testnet --fund` — la clave secreta vive en la config del CLI (`~/.config/stellar/identity/`), nunca en este repo.

## Autorización de usuarios — día 15

### Contrato `chanchita`

Una colecta entre amigos: un **admin** la crea (vía `__constructor(env, admin, meta)`, que corre una sola vez al desplegar) y los **miembros** aportan montos.

- `aportar(miembro, monto)` llama `miembro.require_auth()` **antes** de sumar nada: la transacción solo sigue si esa dirección específica la firmó. Nadie puede aportar "a nombre de" otra persona.
- `cerrar()` llama `admin.require_auth()`: solo el admin puede cerrarla.
- Los tests verifican esto en dos niveles: con `env.mock_all_auths()` + `env.auths()` se comprueba que fue **específicamente** esa dirección la que autorizó (no solo que "alguien" lo hizo); y sin `mock_all_auths()`, un test de `#[should_panic]` demuestra que aportar a nombre de otro, sin su autorización, **falla**.

### El ataque evitado en `libro` (`firmar`)

Antes del día 15, `firmar(autor, mensaje)` no verificaba nada sobre `autor` — cualquiera podía invocar la función pasando la dirección de **otra persona** como autor, y el contrato guardaba esa firma como si esa persona realmente la hubiera hecho. Es un ataque de **suplantación**: alguien atribuyéndose (o atribuyendo a un tercero) una firma que nunca autorizó.

La corrección fue una sola línea, al principio de `firmar`:

```rust
pub fn firmar(env: Env, autor: Address, mensaje: String) -> u32 {
    autor.require_auth();
    // ...
}
```

Ahora la transacción revierte si quien la envía no es, o no está autorizado por, la dirección `autor` que se quiere registrar. El test `nadie_puede_firmar_a_nombre_de_otro_sin_su_autorizacion` (sin `mock_all_auths()`) prueba exactamente esto: firmar sin ninguna autorización real hace panic.

## Manejo de errores tipados — día 16

`chanchita` dejó de usar `panic!`/`unwrap()` en sus funciones públicas: `aportar` y `cerrar` devuelven `Result<T, Error>`, con un enum `#[contracterror]`:

```rust
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    MontoInvalido = 1,
    Cerrada = 2,
    NoInicializada = 3,
    YaCerrada = 4,
}
```

Desplegué la nueva versión en testnet (ID `CC44TJINB3NA5VTQ3D3DP77QQ64M3MRCN34JOQVIVDAMQVUAHKIOLOEE`, [transacción de despliegue](https://stellar.expert/explorer/testnet/tx/b6005cea6cf8dac810fa87f4e427044a458b8e9f5e06c20467d2c64281804e27)) y provoqué cada error real desde el CLI:

| Código | Error | Cuándo pasa | Mensaje amigable para la dApp (semana 4) |
|---|---|---|---|
| `#1` | `MontoInvalido` | `aportar` con `monto <= 0`. Probado en vivo: `stellar contract invoke ... -- aportar --miembro yo --monto 0` → `HostError: Error(Contract, #1)`. | "Ese monto no es válido — tiene que ser mayor que cero." |
| `#2` | `Cerrada` | `aportar` después de que la chanchita ya se cerró. Probado en vivo tras llamar `cerrar`: mismo `aportar` → `Error(Contract, #2)`. | "Esta chanchita ya se cerró, no se puede aportar más." |
| `#3` | `NoInicializada` | La clave `Admin` no está en storage — un estado que `__constructor` siempre evita en un despliegue normal (por eso **no** es reproducible desde el CLI); lo probé solo en un test que borra la clave a propósito. | (defensivo — no debería verse nunca en producción; si aparece, es un bug de otra capa) |
| `#4` | `YaCerrada` | Llamar `cerrar` dos veces. Probado en vivo: segundo `cerrar` → `Error(Contract, #4)`. | "Esta chanchita ya estaba cerrada." |

**Por qué `NoInicializada` queda, aunque no se pueda provocar desde el CLI**: `cerrar()` necesita leer `DataKey::Admin` antes de pedir `require_auth()`. La alternativa era `env.storage().instance().get(&DataKey::Admin).unwrap()` — un `unwrap()` que *nunca debería* fallar con `__constructor`, pero que si algo saliera mal (una migración futura, un bug en otra función que borre esa clave) haría panic genérico en vez de devolver un error con significado. Cambiarlo a `.ok_or(Error::NoInicializada)?` cuesta una línea y convierte un panic ciego en información útil — por eso el test lo prueba borrando la clave manualmente (`env.storage().instance().remove(&DataKey::Admin)`), ya que no hay forma de llegar ahí por el flujo normal del contrato.

## Un token sencillo — día 17

### Contrato `ficha`

`mint(to, monto)` (solo el admin), `balance(id)`, `transfer(from, to, monto)` (`from.require_auth()`, monto positivo, saldo suficiente), más `decimals()` (7, igual que XLM), `name()` y `symbol()`. Cada `mint` y `transfer` emite su propio evento (día 12).

- **Desbordes**: `checked_add`/`checked_sub` en vez de `+`/`-`, igual que en el día 2 — un saldo nunca debería "dar la vuelta" en silencio.
- **Transferirse a uno mismo**: si `from == to`, restar y sumar `monto` a la *misma* clave de storage dos veces se pisaría a sí mismo (la segunda escritura sobrescribiría la primera con el valor equivocado). Por eso `transfer` detecta ese caso aparte: solo valida que el saldo alcance y no toca el storage — el saldo final queda igual al inicial, como se espera.

### La brecha con `SEP-41` / `TokenInterface` (Legendaria)

`soroban_sdk::token::TokenInterface` (la interfaz real que implementa el Stellar Asset Contract) pide:

```rust
fn allowance(env: Env, from: Address, spender: Address) -> i128;
fn approve(env: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32);
fn balance(env: Env, id: Address) -> i128;
fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128);
fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128);
fn burn(env: Env, from: Address, amount: i128);
fn burn_from(env: Env, spender: Address, from: Address, amount: i128);
fn decimals(env: Env) -> u32;
fn name(env: Env) -> String;
fn symbol(env: Env) -> String;
```

`ficha` implementa `balance`, `decimals`, `name`, `symbol` y una versión de `transfer` (que en la interfaz real recibe un `MuxedAddress` en `to`, no un `Address` simple — para soportar cuentas "muxed" de Stellar, que no implementé). Decidí **no** implementar lo que falta:

- **`approve`/`allowance`/`transfer_from`**: el patrón de aprobaciones con expiración (`expiration_ledger`) necesita manejar correctamente qué pasa cuando una allowance vence, extenderle el TTL a esa entrada de storage, y descontarla exactamente una vez por cada `transfer_from` — son varias formas sutiles de dejar un hueco (permitir gastar una allowance vencida, o gastarla dos veces) si no se hace con mucho cuidado.
- **`burn`/`burn_from`**: en sí son simples (`transfer` a una dirección "nula" conceptual, restando del total), pero solo tienen sentido completos junto con `approve`/`transfer_from` (quemar en nombre de alguien más).

**Por qué en producción usaría el SAC en vez de esto**: el Stellar Asset Contract ya es el contrato SEP-41 auditado y usado por toda la red para XLM, USDC, y cualquier activo clásico de Stellar — con el `approve`/`allowance` ya probado contra los casos límite reales (expiración exacta, múltiples gastos parciales, interacción con otros contratos). Escribir mi propia versión de esa lógica para un token real sería reinventar, sin la misma superficie de pruebas, algo que la red ya me da gratis. `ficha` cumplió su propósito de hoy: entender qué hay *detrás* de `balance`/`transfer`/`mint`, no reemplazar al SAC.

## Llamadas entre contratos — día 18

`chanchita` dejó de llevar solo números: ahora mueve tokens SEP-41 de verdad.

- **Constructor**: `__constructor(env, admin, token, meta)` — ahora guarda también la dirección del contrato del token con el que opera.
- **`aportar`**: después de validar (monto positivo, no cerrada), llama `token::Client::new(&env, &token).transfer(&miembro, &env.current_contract_address(), &monto)`. El `miembro` ya hizo `require_auth()` al entrar a `aportar` — esa misma autorización cubre la transferencia que `chanchita` hace en su nombre, porque ocurre dentro de la misma invocación (la autorización es por árbol de llamadas, no por cada letra de código).
- **`retirar(beneficiario)`** (Builder): solo el admin, solo si `total >= meta` (si no, `Error::MetaNoAlcanzada`), transfiere **todo** el saldo del contrato (consultado con `token_client.balance(&env.current_contract_address())`, no un número que llevemos nosotros aparte) al beneficiario.
- En los tests, en vez de desplegar XLM real se usa `env.register_stellar_asset_contract_v2(admin)` — un Stellar Asset Contract de prueba — y `token::StellarAssetClient::mint` para dar saldo inicial a los miembros.

### La prueba de que no depende del SAC (Legendaria)

`chanchita` nunca importa nada específico del SAC — solo usa `soroban_sdk::token::Client`, la interfaz genérica SEP-41. Para demostrarlo, el test `funciona_igual_con_el_token_ficha_del_dia_17_que_con_un_sac` importa el **propio** `.wasm` de `ficha` (el contrato del día 17) con `contractimport!` y lo registra como el token de una `chanchita` nueva, sin tocar una sola línea de `chanchita`:

```rust
mod ficha_contrato {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/ficha.wasm");
}
```

El mismo flujo (`aportar` mueve saldo del miembro al contrato) funciona igual con `ficha` que con el SAC de prueba. **Nota de build**: este test necesita que `ficha.wasm` ya esté compilado (`stellar contract build` compila todo el workspace, incluido `ficha`, antes de que `cargo test -p chanchita` pueda compilar este test) — es una dependencia de orden de build, no de Cargo en sí.

## Por qué `no_std`, y qué hacen los ajustes del `Cargo.toml`

- **`#![no_std]`**: un contrato corre dentro de una VM Wasm determinista embebida en cada nodo validador, sin sistema operativo ni heap del tamaño que asume la librería estándar de Rust. `no_std` quita esa dependencia; por eso usamos los tipos propios de `soroban_sdk` (su `String`, `Vec`, etc.) en vez de `std::`.
- **`crate-type = ["lib", "cdylib"]`** (en el `Cargo.toml` del contrato): `lib` es la librería Rust normal (la que usan `cargo test` y el resto del código Rust); `cdylib` es una librería dinámica sin el runtime de Rust — el formato que `stellar contract build` convierte al `.wasm` final que se despliega. Con los dos, el mismo código sirve para probar con `cargo test` y para compilar a Wasm con `stellar contract build`.
- **Perfil `release` del workspace** (`[profile.release]`): `opt-level = "z"` optimiza por tamaño (no velocidad), `strip = "symbols"` quita metadata de depuración, `lto = true` y `codegen-units = 1` permiten optimizar el programa completo en vez de módulo por módulo — todo apunta a minimizar el `.wasm`, porque en la red cada byte desplegado y cada paso de ejecución cuesta. `panic = "abort"`: si algo hace panic, el programa se detiene de inmediato en vez de "desenrollar la pila" (unwind) buscando quién lo atrape — más chico y más simple, coherente con que en un contrato un panic siempre revierte toda la transacción, nunca se "recupera" a medias.
- **`overflow-checks = true`**: fuerza a que los desbordes de enteros (día 2 de la Semana 1: `checked_add` vs `saturating_add`) hagan panic incluso en modo `release`, donde normalmente Rust los deja "dar la vuelta" en silencio por rendimiento. En un contrato que maneja dinero, preferís que la transacción entera se revierta (panic) a que un balance se corrompa sin avisar — el mismo principio del día 2, ahora aplicado a nivel de todo el workspace.

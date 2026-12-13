# Soroban Project

## Project Structure

This repository uses the recommended structure for a Soroban project:

```text
.
├── contracts
│   └── libro
│       ├── src
│       │   ├── lib.rs
│       │   └── test.rs
│       └── Cargo.toml
├── Cargo.toml
└── README.md
```

- New Soroban contracts can be put in `contracts`, each in their own directory. Ya hay un contrato `libro` para empezar.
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
}
#[soroban_sdk::contracttype(export = false)]
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Firma {
    pub autor: soroban_sdk::Address,
    pub mensaje: soroban_sdk::String,
}
```

- Cinco funciones exportadas: `hola`, `version`, `contar_letras`, `previsualizar`, `es_mensaje_valido`.
- `nombre`/`texto`/`mensaje: soroban_sdk::String` — el `String` propio del SDK, no el `std::String` de la Semana 1 (el contrato es `no_std`).
- `version` devuelve `soroban_sdk::Symbol`, el tipo de "etiqueta corta y barata" (hasta 32 caracteres) que usamos con `symbol_short!("v1")`.
- `previsualizar` devuelve `Firma`, nuestro propio tipo marcado con `#[contracttype]` — la interfaz lo documenta aparte, con sus propios campos (`autor: Address`, `mensaje: String`).
- Dato curioso: aunque escribí `version()` y `contar_letras(texto)` **sin** el parámetro `env` en el código Rust (porque mi lógica no lo necesita), la interfaz compilada **sí** muestra `env: soroban_sdk::Env` como primer argumento en las cinco funciones. Esto es el SDK documentando que toda invocación necesita un `Env` para cruzar hacia el host — es parte del protocolo de llamada, no de la lógica que yo escribí; el cliente/CLI lo inyecta solo.

### Tamaño del `.wasm`

```
Wasm File: target\wasm32v1-none\release\libro.wasm (1289 bytes)
Wasm Hash: 994d494629689fe16ad6ae7f3c049ef4aa3719ec74682c2229ad1020b3bf5799
Exported Functions: 5 found
  • contar_letras
  • es_mensaje_valido
  • hola
  • previsualizar
  • version
```

Subió de 658 a 1289 bytes al pasar de 1 a 5 funciones — casi el doble, coherente con que cada función pública agrega su propio código y su entrada en la tabla de exports del Wasm. Sigue siendo chico porque `no_std` no arrastra runtime, y los tests (`test.rs`) no entran al binario gracias a `#[cfg(test)]` (ver Semana 1, día 1).

## Por qué `no_std`, y qué hacen los ajustes del `Cargo.toml`

- **`#![no_std]`**: un contrato corre dentro de una VM Wasm determinista embebida en cada nodo validador, sin sistema operativo ni heap del tamaño que asume la librería estándar de Rust. `no_std` quita esa dependencia; por eso usamos los tipos propios de `soroban_sdk` (su `String`, `Vec`, etc.) en vez de `std::`.
- **`crate-type = ["lib", "cdylib"]`** (en el `Cargo.toml` del contrato): `lib` es la librería Rust normal (la que usan `cargo test` y el resto del código Rust); `cdylib` es una librería dinámica sin el runtime de Rust — el formato que `stellar contract build` convierte al `.wasm` final que se despliega. Con los dos, el mismo código sirve para probar con `cargo test` y para compilar a Wasm con `stellar contract build`.
- **Perfil `release` del workspace** (`[profile.release]`): `opt-level = "z"` optimiza por tamaño (no velocidad), `strip = "symbols"` quita metadata de depuración, `lto = true` y `codegen-units = 1` permiten optimizar el programa completo en vez de módulo por módulo — todo apunta a minimizar el `.wasm`, porque en la red cada byte desplegado y cada paso de ejecución cuesta. `panic = "abort"`: si algo hace panic, el programa se detiene de inmediato en vez de "desenrollar la pila" (unwind) buscando quién lo atrape — más chico y más simple, coherente con que en un contrato un panic siempre revierte toda la transacción, nunca se "recupera" a medias.
- **`overflow-checks = true`**: fuerza a que los desbordes de enteros (día 2 de la Semana 1: `checked_add` vs `saturating_add`) hagan panic incluso en modo `release`, donde normalmente Rust los deja "dar la vuelta" en silencio por rendimiento. En un contrato que maneja dinero, preferís que la transacción entera se revierta (panic) a que un balance se corrompa sin avisar — el mismo principio del día 2, ahora aplicado a nivel de todo el workspace.

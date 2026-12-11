# Semana 1 · Rust sin dolor

Lo que aprendí resolviendo los días 1 a 7, antes de tocar Soroban:

- **Día 1-2**: Cargo y tests (`cargo test`) en vez de un `main` con prints, y por qué el dinero se maneja como enteros (`i128`, stroops) y nunca como `f64`.
- **Día 3**: ownership y borrowing. Cada valor tiene un único dueño; para usarlo sin quedármelo, lo presto con `&` (lectura) o `&mut` (escritura, exclusivo). Los lifetimes (`'a`) le dicen al compilador cuánto puede vivir una referencia, para que nunca apunte a memoria ya liberada.
- **Día 4**: `struct` + `impl` para agrupar datos y comportamiento, `enum` para "una de varias opciones" con datos adentro, y `derive` para generar `Debug`/`Clone`/`PartialEq` sin escribirlos a mano.
- **Día 5**: `Option<T>` y `Result<T, E>` en vez de `null`/excepciones. El operador `?` propaga errores sin anidar `match`. Nunca `unwrap()` en código real: un panic en un contrato revierte toda la transacción.
- **Día 7**: `trait` para comportamiento compartido (como una interfaz, con métodos default opcionales) y genéricos (`<T: Trait>`) para escribir una función una sola vez para muchos tipos, sin costo en tiempo de ejecución porque Rust genera código específico por tipo en compilación.

## `impl Trait` / genéricos vs. `dyn Trait`

Son las dos formas de polimorfismo en Rust, y resuelven problemas distintos:

- **Genéricos (`<T: Activo>`)**: el compilador sabe el tipo concreto en cada punto de uso y genera una copia del código especializada para ese tipo (*monomorphization*). Cero costo extra en tiempo de ejecución, pero **no puedes mezclar tipos distintos en la misma colección** (un `Vec<T>` es siempre del mismo `T`), y el tipo tiene que conocerse en compilación.
- **`dyn Trait` (ej. `Box<dyn Activo>`)**: en vez de generar código por tipo, guardas un puntero + una tabla de métodos (vtable) y el método correcto se resuelve **en tiempo de ejecución**. Esto permite mezclar tipos distintos en una misma colección (`Vec<(Box<dyn Activo>, i128)>` con `Xlm` y `Usdc` juntos), a cambio de una pequeña indirección extra en cada llamada.

Regla práctica: genéricos cuando el tipo es fijo y quieres velocidad máxima; `dyn Trait` cuando necesitas una colección heterogénea o no conoces el tipo exacto hasta ejecutar.

## Por qué esto importa para Soroban

Los tokens en Stellar siguen la interfaz estándar SEP-41, implementada en `soroban_sdk` como el trait `TokenInterface`: exactamente el patrón de este día (un trait que define qué funciones debe tener *cualquier* token). La Semana 2 arranca escribiendo contratos de verdad sobre esta misma base.

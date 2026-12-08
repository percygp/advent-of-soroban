use dia_01::saludo;
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first() {
        Some(nombre) => println!("{}", saludo(nombre)),
        None => println!("Uso: cargo run -- <nombre>"),
    }
}

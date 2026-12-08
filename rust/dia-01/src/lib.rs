pub fn saludo(nombre: &str) -> String {
    format!("¡Hola, {}!", nombre)
}

pub fn saludo_en(nombre: &str, idioma: &str) -> String {
    match idioma {
        "en" => format!("Hello, {}!", nombre),
        "pt" => format!("Olá, {}!", nombre),
        _ => saludo(nombre),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saluda_por_nombre() {
        assert_eq!(saludo("Ana"), "¡Hola, Ana!");
    }

    #[test]
    fn saluda_en_espanol_por_defecto() {
        assert_eq!(saludo_en("Ana", "es"), "¡Hola, Ana!");
        assert_eq!(saludo_en("Ana", "fr"), "¡Hola, Ana!");
    }

    #[test]
    fn saluda_en_ingles() {
        assert_eq!(saludo_en("Ana", "en"), "Hello, Ana!");
    }

    #[test]
    fn saluda_en_portugues() {
        assert_eq!(saludo_en("Ana", "pt"), "Olá, Ana!");
    }
}

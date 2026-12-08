pub fn total_letras(palabras: &[String]) -> usize {
    palabras.iter().map(|p| p.len()).sum()
}

pub fn gritar(texto: &mut String) {
    *texto = texto.to_uppercase();
    texto.push('!');
}

// 'a dice: "el resultado vive, como máximo, tanto como el más corto de a y b".
// El compilador usa esa anotación para rechazar cualquier uso del resultado
// una vez que a o b ya no existan, evitando una referencia colgante.
pub fn mas_larga<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_pierdo_mis_palabras() {
        let palabras = vec![String::from("Inti"), String::from("Raymi")];
        let n = total_letras(&palabras);
        assert_eq!(n, 9);
        assert_eq!(palabras.len(), 2);
    }

    #[test]
    fn grita_en_mayusculas_con_signo() {
        let mut texto = String::from("hola");
        gritar(&mut texto);
        assert_eq!(texto, "HOLA!");
    }

    #[test]
    fn devuelve_el_texto_mas_largo() {
        assert_eq!(mas_larga("Inti", "Raymi"), "Raymi");
        assert_eq!(mas_larga("abc", "ab"), "abc");
    }

    #[test]
    fn mas_larga_no_puede_sobrevivir_a_sus_entradas() {
        let resultado;
        let externo = String::from("larga de verdad");
        {
            let corta = String::from("hi");
            resultado = mas_larga(&externo, &corta);
            assert_eq!(resultado, "larga de verdad");
        }
        // Si `mas_larga` hubiera elegido a `corta` y quisiéramos usar `resultado`
        // aquí, después de que `corta` se liberó, el compilador rechazaría el
        // código con "borrowed value does not live long enough":
        // let resultado2;
        // {
        //     let corta2 = String::from("x");
        //     resultado2 = mas_larga(&corta2, &String::from("a"));
        // }
        // println!("{}", resultado2); // ❌ `corta2` ya no existe aquí
    }
}

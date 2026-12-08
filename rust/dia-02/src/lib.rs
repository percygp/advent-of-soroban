pub const STROOPS_POR_XLM: i128 = 10_000_000;

pub fn contar_pares(hasta: u32) -> u32 {
    let mut cuenta = 0;
    for n in 1..=hasta {
        if n % 2 == 0 {
            cuenta += 1;
        }
    }
    cuenta
}

pub fn stroops_a_xlm(stroops: i128) -> (i128, i128) {
    (stroops / STROOPS_POR_XLM, stroops % STROOPS_POR_XLM)
}

pub fn suma_segura(a: u32, b: u32) -> Option<u32> {
    a.checked_add(b)
}

pub fn suma_tope(a: u32, b: u32) -> u32 {
    a.saturating_add(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuenta_pares() {
        assert_eq!(contar_pares(10), 5);
        assert_eq!(contar_pares(0), 0);
    }

    #[test]
    fn convierte_stroops_a_xlm() {
        assert_eq!(stroops_a_xlm(25_000_000), (2, 5_000_000));
        assert_eq!(stroops_a_xlm(0), (0, 0));
    }

    #[test]
    fn suma_con_overflow_falla_en_vez_de_dar_la_vuelta() {
        // En un contrato de dinero preferimos que la operación falle (None) y el
        // caller decida qué hacer, en vez de saturar en silencio y mentir sobre el
        // balance real: saturar oculta un error que debería frenar la transacción.
        assert_eq!(suma_segura(u32::MAX, 1), None);
        assert_eq!(suma_segura(2, 3), Some(5));
    }

    #[test]
    fn suma_tope_se_queda_en_el_maximo() {
        assert_eq!(suma_tope(u32::MAX, 1), u32::MAX);
        assert_eq!(suma_tope(2, 3), 5);
    }
}

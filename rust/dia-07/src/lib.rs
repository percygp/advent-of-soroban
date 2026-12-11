pub trait Activo {
    fn codigo(&self) -> String;
    fn decimales(&self) -> u32;

    fn nombre(&self) -> String {
        self.codigo()
    }
}

pub struct Xlm;
pub struct Usdc;

impl Activo for Xlm {
    fn codigo(&self) -> String {
        "XLM".to_string()
    }

    fn decimales(&self) -> u32 {
        7
    }
}

impl Activo for Usdc {
    fn codigo(&self) -> String {
        "USDC".to_string()
    }

    fn decimales(&self) -> u32 {
        7
    }

    fn nombre(&self) -> String {
        "USD Coin".to_string()
    }
}

pub fn formatear<T: Activo + ?Sized>(activo: &T, monto: i128) -> String {
    let unidad: i128 = 10i128.pow(activo.decimales());
    let entero = monto / unidad;
    let decimal = (monto % unidad).abs();
    format!(
        "{}.{:0width$} {}",
        entero,
        decimal,
        activo.codigo(),
        width = activo.decimales() as usize
    )
}

pub fn mayor<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter();
    let primero = *iter.next()?;
    Some(iter.fold(primero, |max, &x| if x > max { x } else { max }))
}

pub fn imprimir_portafolio(portafolio: &[(Box<dyn Activo>, i128)]) -> Vec<String> {
    portafolio
        .iter()
        .map(|(activo, monto)| formatear(activo.as_ref(), *monto))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activos() {
        assert_eq!(Xlm.codigo(), "XLM");
        assert_eq!(Usdc.decimales(), 7);
    }

    #[test]
    fn formatea_un_monto_con_decimales() {
        assert_eq!(formatear(&Xlm, 125_000_000), "12.5000000 XLM");
    }

    #[test]
    fn formatea_monto_cero() {
        assert_eq!(formatear(&Xlm, 0), "0.0000000 XLM");
    }

    #[test]
    fn encuentra_el_mayor_en_distintos_tipos() {
        assert_eq!(mayor(&[3, 7, 2]), Some(7));
        assert_eq!(mayor(&[1.5, 0.2, 9.9]), Some(9.9));
        assert_eq!(mayor::<i32>(&[]), None);
    }

    #[test]
    fn nombre_por_defecto_y_sobrescrito() {
        assert_eq!(Xlm.nombre(), "XLM");
        assert_eq!(Usdc.nombre(), "USD Coin");
    }

    #[test]
    fn imprime_un_portafolio_de_activos_mezclados() {
        let portafolio: Vec<(Box<dyn Activo>, i128)> =
            vec![(Box::new(Xlm), 125_000_000), (Box::new(Usdc), 50_000_000)];
        assert_eq!(
            imprimir_portafolio(&portafolio),
            vec!["12.5000000 XLM", "5.0000000 USDC"]
        );
    }
}

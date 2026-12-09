const STROOPS_POR_XLM: i128 = 10_000_000;

#[derive(Debug, PartialEq)]
pub struct Billetera {
    pub duenio: String,
    pub saldo: u64,
}

#[derive(Debug, PartialEq)]
pub enum ErrorBilletera {
    MontoCero,
    SaldoInsuficiente,
}

impl Billetera {
    pub fn nueva(duenio: &str) -> Self {
        Self {
            duenio: duenio.to_string(),
            saldo: 0,
        }
    }

    pub fn depositar(&mut self, monto: u64) {
        self.saldo += monto;
    }

    pub fn retirar(&mut self, monto: u64) -> Result<u64, ErrorBilletera> {
        if monto == 0 {
            return Err(ErrorBilletera::MontoCero);
        }
        if monto > self.saldo {
            return Err(ErrorBilletera::SaldoInsuficiente);
        }
        self.saldo -= monto;
        Ok(self.saldo)
    }
}

pub fn buscar<'a>(billeteras: &'a [Billetera], duenio: &str) -> Option<&'a Billetera> {
    billeteras.iter().find(|b| b.duenio == duenio)
}

pub fn transferir(
    origen: &mut Billetera,
    destino: &mut Billetera,
    monto: u64,
) -> Result<(), ErrorBilletera> {
    origen.retirar(monto)?;
    destino.depositar(monto);
    Ok(())
}

#[derive(Debug, PartialEq)]
pub enum ErrorParseo {
    Vacio,
    Negativo,
    DemasiadosDecimales,
    Invalido,
}

pub fn parsear_xlm(texto: &str) -> Result<i128, ErrorParseo> {
    if texto.is_empty() {
        return Err(ErrorParseo::Vacio);
    }
    if texto.starts_with('-') {
        return Err(ErrorParseo::Negativo);
    }

    let mut partes = texto.splitn(2, '.');
    let entero_str = partes.next().unwrap_or("");
    let decimal_str = partes.next().unwrap_or("");

    if decimal_str.len() > 7 {
        return Err(ErrorParseo::DemasiadosDecimales);
    }

    let entero: i128 = entero_str.parse().map_err(|_| ErrorParseo::Invalido)?;
    let decimal_rellenado = format!("{:0<7}", decimal_str);
    let decimal: i128 = decimal_rellenado.parse().map_err(|_| ErrorParseo::Invalido)?;

    Ok(entero * STROOPS_POR_XLM + decimal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errores_claros() {
        let mut b = Billetera::nueva("Ana");
        b.depositar(50);
        assert_eq!(b.retirar(0), Err(ErrorBilletera::MontoCero));
        assert_eq!(b.retirar(80), Err(ErrorBilletera::SaldoInsuficiente));
        assert_eq!(b.retirar(20), Ok(30));
    }

    #[test]
    fn busca_por_duenio() {
        let billeteras = vec![Billetera::nueva("Ana"), Billetera::nueva("Beto")];
        assert_eq!(buscar(&billeteras, "Beto"), Some(&billeteras[1]));
        assert_eq!(buscar(&billeteras, "Carla"), None);
    }

    #[test]
    fn transfiere_entre_billeteras() {
        let mut origen = Billetera::nueva("Ana");
        let mut destino = Billetera::nueva("Beto");
        origen.depositar(100);

        assert_eq!(transferir(&mut origen, &mut destino, 40), Ok(()));
        assert_eq!(origen.saldo, 60);
        assert_eq!(destino.saldo, 40);
    }

    #[test]
    fn transferencia_fallida_no_cambia_el_destino() {
        let mut origen = Billetera::nueva("Ana");
        let mut destino = Billetera::nueva("Beto");
        destino.depositar(10);

        assert_eq!(
            transferir(&mut origen, &mut destino, 40),
            Err(ErrorBilletera::SaldoInsuficiente)
        );
        assert_eq!(origen.saldo, 0);
        assert_eq!(destino.saldo, 10);
    }

    #[test]
    fn parsea_xlm_con_decimales() {
        assert_eq!(parsear_xlm("12.5"), Ok(125_000_000));
    }

    #[test]
    fn parsea_el_minimo_representable() {
        assert_eq!(parsear_xlm("0.0000001"), Ok(1));
    }

    #[test]
    fn parsea_entero_sin_punto() {
        assert_eq!(parsear_xlm("5"), Ok(50_000_000));
    }

    #[test]
    fn rechaza_mas_de_siete_decimales() {
        assert_eq!(
            parsear_xlm("1.12345678"),
            Err(ErrorParseo::DemasiadosDecimales)
        );
    }

    #[test]
    fn rechaza_negativos() {
        assert_eq!(parsear_xlm("-1.5"), Err(ErrorParseo::Negativo));
    }

    #[test]
    fn rechaza_texto_vacio() {
        assert_eq!(parsear_xlm(""), Err(ErrorParseo::Vacio));
    }
}

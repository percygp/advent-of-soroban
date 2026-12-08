#[derive(Debug, Clone, PartialEq)]
pub struct Billetera {
    pub duenio: String,
    pub saldo: u64,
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

    pub fn retirar(&mut self, monto: u64) -> bool {
        if monto > self.saldo {
            return false;
        }
        self.saldo -= monto;
        true
    }

    pub fn aplicar(&mut self, ops: &[Operacion]) -> Vec<Movimiento> {
        ops.iter()
            .map(|op| {
                match op {
                    Operacion::Deposito(monto) => self.depositar(*monto),
                    Operacion::Retiro(monto) => {
                        self.retirar(*monto);
                    }
                }
                Movimiento {
                    operacion: op.clone(),
                    saldo_resultante: self.saldo,
                }
            })
            .collect()
    }
}

impl std::fmt::Display for Billetera {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} stroops", self.duenio, self.saldo)
    }
}

pub enum Red {
    Testnet,
    Mainnet,
}

impl Red {
    pub fn passphrase(&self) -> &'static str {
        match self {
            Red::Testnet => "Test SDF Network ; September 2015",
            Red::Mainnet => "Public Global Stellar Network ; September 2015",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operacion {
    Deposito(u64),
    Retiro(u64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Movimiento {
    pub operacion: Operacion,
    pub saldo_resultante: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposita_y_retira() {
        let mut b = Billetera::nueva("Ana");
        b.depositar(100);
        assert!(b.retirar(40));
        assert!(!b.retirar(100));
        assert_eq!(b.saldo, 60);
    }

    #[test]
    fn passphrase_por_red() {
        assert_eq!(Red::Testnet.passphrase(), "Test SDF Network ; September 2015");
        assert_eq!(
            Red::Mainnet.passphrase(),
            "Public Global Stellar Network ; September 2015"
        );
    }

    #[test]
    fn aplica_una_secuencia_de_operaciones() {
        let mut b = Billetera::nueva("Ana");
        b.aplicar(&[
            Operacion::Deposito(100),
            Operacion::Retiro(40),
            Operacion::Deposito(10),
        ]);
        assert_eq!(b.saldo, 70);
    }

    #[test]
    fn aplicar_devuelve_el_historial_con_saldo_resultante() {
        let mut b = Billetera::nueva("Ana");
        let historial = b.aplicar(&[Operacion::Deposito(100), Operacion::Retiro(40)]);
        assert_eq!(
            historial,
            vec![
                Movimiento {
                    operacion: Operacion::Deposito(100),
                    saldo_resultante: 100
                },
                Movimiento {
                    operacion: Operacion::Retiro(40),
                    saldo_resultante: 60
                },
            ]
        );
    }

    #[test]
    fn billetera_se_imprime_con_display() {
        let mut b = Billetera::nueva("Ana");
        b.depositar(60);
        assert_eq!(format!("{}", b), "Ana: 60 stroops");
    }
}

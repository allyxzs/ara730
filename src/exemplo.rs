//! Plano de demonstração embutido (mesmo texto de `exemplo/plano.txt`).

use crate::nucleo::{analisar_plano, simular, Plano, Resultado};

pub const PLANO_DEMO: &str = include_str!("../exemplo/plano.txt");

pub fn plano_demo() -> Plano {
    analisar_plano(PLANO_DEMO).expect("plano de demonstração válido")
}

pub fn resultado_demo() -> (Plano, Resultado) {
    let p = plano_demo();
    let r = simular(&p);
    (p, r)
}

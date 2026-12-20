//! Fuente de azar del sorteo.
//!
//! La predeterminada usa el generador criptográfico del sistema operativo y descarta los
//! valores que meterían sesgo (muestreo por rechazo): cada boleto tiene exactamente la
//! misma probabilidad. Las pruebas usan una fuente fija para que los resultados se repitan.

/// Entrega enteros uniformes en `[0, n)`.
pub trait Azar {
    /// `n` debe ser mayor que 0.
    fn below(&mut self, n: u32) -> u32;
}

/// Generador criptográfico del sistema (en Windows, `ProcessPrng`).
#[derive(Debug, Default, Clone, Copy)]
pub struct AzarSeguro;

impl Azar for AzarSeguro {
    fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "below(0) no tiene resultado");
        let range = 1u64 << 32;
        // Los valores desde `limit` se descartan: así todos los restos módulo n salen igual de seguido.
        let limit = range - range % u64::from(n);
        loop {
            let mut buf = [0u8; 4];
            getrandom::fill(&mut buf).expect("el sistema no entregó números al azar");
            let v = u64::from(u32::from_le_bytes(buf));
            if v < limit {
                return (v % u64::from(n)) as u32;
            }
        }
    }
}

/// Elige un índice con probabilidad proporcional a su peso (sus boletos).
/// Devuelve `None` si no hay boletos.
pub fn pick_weighted(azar: &mut dyn Azar, weights: &[u32]) -> Option<usize> {
    let total: u64 = weights.iter().map(|&w| u64::from(w)).sum();
    if total == 0 {
        return None;
    }
    let total = u32::try_from(total).expect("demasiados boletos para un sorteo");
    let mut r = azar.below(total);
    for (i, &w) in weights.iter().enumerate() {
        if r < w {
            return Some(i);
        }
        r -= w;
    }
    unreachable!("r siempre cae dentro de algún peso")
}

/// Baraja una lista en su lugar (Fisher–Yates).
pub fn shuffle<T>(azar: &mut dyn Azar, items: &mut [T]) {
    for i in (1..items.len()).rev() {
        let j = azar.below(i as u32 + 1) as usize;
        items.swap(i, j);
    }
}

/// Fuente fija para pruebas: devuelve los valores dados, en orden y en ciclo (módulo n).
#[cfg(test)]
#[derive(Debug, Clone)]
pub struct AzarFijo {
    values: Vec<u32>,
    next: usize,
}

#[cfg(test)]
impl AzarFijo {
    pub fn new(values: &[u32]) -> Self {
        Self {
            values: values.to_vec(),
            next: 0,
        }
    }
}

#[cfg(test)]
impl Azar for AzarFijo {
    fn below(&mut self, n: u32) -> u32 {
        let v = self.values[self.next % self.values.len()];
        self.next += 1;
        v % n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_respeta_el_rango() {
        let mut a = AzarSeguro;
        for n in [1, 2, 3, 7, 1000, u32::MAX] {
            for _ in 0..200 {
                assert!(a.below(n) < n);
            }
        }
    }

    #[test]
    fn pick_weighted_respeta_los_pesos() {
        // pesos 3,1,1 → los valores 0..3 caen en el primero, 3 en el segundo, 4 en el tercero.
        let mut a = AzarFijo::new(&[0, 2, 3, 4]);
        let w = [3, 1, 1];
        let got: Vec<_> = (0..4).map(|_| pick_weighted(&mut a, &w).unwrap()).collect();
        assert_eq!(got, vec![0, 0, 1, 2]);
        assert_eq!(pick_weighted(&mut a, &[]), None);
        assert_eq!(pick_weighted(&mut a, &[0, 0]), None);
    }

    #[test]
    fn pick_weighted_nunca_elige_peso_cero() {
        let mut a = AzarSeguro;
        for _ in 0..2000 {
            assert_eq!(pick_weighted(&mut a, &[0, 5, 0]), Some(1));
        }
    }

    #[test]
    fn sorteo_justo_con_200_mil_sorteos() {
        // Un sub con suerte 3x y dos personas normales: el sub debe ganar ~60 % y cada otro ~20 %.
        let mut a = AzarSeguro;
        let mut wins = [0u32; 3];
        let n = 200_000;
        for _ in 0..n {
            wins[pick_weighted(&mut a, &[3, 1, 1]).unwrap()] += 1;
        }
        let p = |i: usize| f64::from(wins[i]) / f64::from(n);
        assert!((p(0) - 0.6).abs() < 0.006, "sub {:.4}", p(0));
        assert!((p(1) - 0.2).abs() < 0.006, "normal {:.4}", p(1));
        assert!((p(2) - 0.2).abs() < 0.006, "normal {:.4}", p(2));
    }

    #[test]
    fn shuffle_mueve_todas_las_posiciones_por_igual() {
        // Con 3 elementos hay 6 órdenes; cada uno debe salir ~1/6 de las veces.
        let mut a = AzarSeguro;
        let mut counts = std::collections::HashMap::new();
        let n = 60_000;
        for _ in 0..n {
            let mut v = [1, 2, 3];
            shuffle(&mut a, &mut v);
            *counts.entry(v).or_insert(0u32) += 1;
        }
        assert_eq!(counts.len(), 6);
        for (orden, c) in counts {
            let p = f64::from(c) / f64::from(n);
            assert!((p - 1.0 / 6.0).abs() < 0.01, "{orden:?} {p:.4}");
        }
    }
}

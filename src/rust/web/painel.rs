//! Motor local do painel. A interface fornece texto normalizado e recebe índices.
//! Na fronteira com JavaScript, NaN representa um valor numérico em falta.
use std::cell::RefCell;

#[derive(Default)]
struct Lote {
    texto: String,
    distrito: String,
    concelho: String,
    minimo: f64,
    mercado: bool,
}
#[derive(Default)]
struct Painel {
    entrada: Vec<u8>,
    lotes: Vec<Lote>,
    pesquisa: Lote,
    favoritos: bool,
    valores: Vec<f64>,
    comparaveis: u32,
}
impl Painel {
    fn ler(&self, minimo: f64, mercado: bool) -> Lote {
        let mut partes = std::str::from_utf8(&self.entrada)
            .unwrap_or_default()
            .splitn(3, '\0');
        Lote {
            distrito: partes.next().unwrap_or_default().to_owned(),
            concelho: partes.next().unwrap_or_default().to_owned(),
            texto: partes.next().unwrap_or_default().to_owned(),
            minimo,
            mercado,
        }
    }
    fn selecionar(&mut self, indice: usize, favorito: bool) -> u32 {
        let Some(i) = self.lotes.get(indice) else {
            return 0;
        };
        let q = &self.pesquisa;
        if (q.mercado && !i.mercado)
            || (self.favoritos && !favorito)
            || (!q.minimo.is_nan() && (!i.minimo.is_finite() || i.minimo > q.minimo))
            || !i.texto.contains(&q.texto)
        {
            return 0;
        }
        if (!q.distrito.is_empty() && i.distrito != q.distrito)
            || (!q.concelho.is_empty() && i.concelho != q.concelho)
        {
            return 1;
        }
        if i.minimo.is_finite() {
            self.valores.push(i.minimo);
        }
        self.comparaveis += u32::from(i.mercado);
        2
    }
}
thread_local! { static ESTADO: RefCell<Painel> = RefCell::default(); }

#[unsafe(no_mangle)]
pub extern "C" fn entrada(n: usize) -> *mut u8 {
    ESTADO.with_borrow_mut(|p| {
        p.entrada.resize(n, 0);
        p.entrada.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn inserir(minimo: f64, mercado: bool) -> usize {
    ESTADO.with_borrow_mut(|p| {
        p.lotes.push(p.ler(minimo, mercado));
        p.lotes.len() - 1
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn pesquisar(limite: f64, mercado: bool, favoritos: bool) {
    ESTADO.with_borrow_mut(|p| {
        p.pesquisa = p.ler(limite, mercado);
        p.favoritos = favoritos;
        p.valores.clear();
        p.comparaveis = 0;
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn selecionar(indice: usize, favorito: bool) -> u32 {
    ESTADO.with_borrow_mut(|p| p.selecionar(indice, favorito))
}
#[unsafe(no_mangle)]
pub extern "C" fn comparaveis() -> u32 {
    ESTADO.with_borrow(|p| p.comparaveis)
}
#[unsafe(no_mangle)]
pub extern "C" fn mediana() -> f64 {
    ESTADO.with_borrow_mut(|p| {
        let n = p.valores.len();
        if n == 0 {
            return f64::NAN;
        }
        let (antes, meio, _) = p.valores.select_nth_unstable_by(n / 2, f64::total_cmp);
        if n % 2 == 1 {
            *meio
        } else {
            (*meio + antes.iter().copied().fold(f64::NEG_INFINITY, f64::max)) / 2.0
        }
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn menor() -> f64 {
    ESTADO.with_borrow(|p| {
        p.valores
            .iter()
            .copied()
            .reduce(f64::min)
            .unwrap_or(f64::NAN)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn preco(minimo: f64, lance: f64) -> f64 {
    if minimo > 0.0 {
        minimo.max(lance)
    } else {
        f64::NAN
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn metro(minimo: f64, lance: f64, area: f64) -> f64 {
    if area > 0.0 {
        preco(minimo, lance) / area
    } else {
        f64::NAN
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn reducao(minimo: f64, base: f64) -> f64 {
    if base > 0.0 {
        100.0 * (1.0 - minimo / base)
    } else {
        f64::NAN
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn ordenar(x: f64, y: f64, desc: bool) -> f64 {
    if x.is_nan() {
        return if y.is_nan() { 0.0 } else { 1.0 };
    }
    if y.is_nan() {
        return -1.0;
    }
    if desc { y - x } else { x - y }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colunas_e_desconhecidos() {
        assert_eq!(preco(200., 300.), 300.);
        assert_eq!(metro(200., f64::NAN, 50.), 4.);
        assert!(metro(200., 300., 0.).is_nan());
        assert_eq!(reducao(150., 200.), 25.);
        assert!(ordenar(f64::NAN, 200., true) > 0.);
        assert!(ordenar(1., 2., true) > 0.);
    }
    #[test]
    fn filtrar_e_medir() {
        ESTADO.with_borrow_mut(|p| p.entrada = b"faro\0tavira\0apartamento".to_vec());
        for v in [30., 10., 20., 40., f64::NAN] {
            inserir(v, true);
        }
        ESTADO.with_borrow_mut(|p| p.entrada = b"\0\0apart".to_vec());
        pesquisar(f64::NAN, true, false);
        for i in 0..5 {
            assert_eq!(selecionar(i, false), 2);
        }
        assert_eq!(comparaveis(), 5);
        assert_eq!(mediana(), 25.);
        assert_eq!(menor(), 10.);
        pesquisar(30., false, true);
        assert_eq!(selecionar(0, false), 0);
        for i in 0..3 {
            assert_eq!(selecionar(i, true), 2);
        }
        assert_eq!(selecionar(3, true), 0);
        assert_eq!(selecionar(4, true), 0);
        assert_eq!(mediana(), 20.);
        ESTADO.with_borrow_mut(|p| p.entrada = b"porto\0\0".to_vec());
        pesquisar(f64::NAN, false, false);
        assert_eq!(selecionar(0, false), 1);
        assert!(mediana().is_nan());
    }
}

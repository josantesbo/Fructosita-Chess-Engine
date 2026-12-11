//! Evaluación con la red neuronal propia de Fructosita, entrenada con datos
//! propios (`dual/nn_proto.py`, `data/gen1`). Forma parte del motor desde la
//! versión 3.5.0 (origen: EXP-NNUE-001, rama `exp-nnue-001`).
//!
//! Red: 768 entradas (pieza × casilla) vistas desde cada bando, una primera capa
//! compartida de H neuronas con ReLU y una salida lineal sobre las 2·H
//! activaciones. Valor en centipeones para el bando al turno:
//!   escala · (v1 · relu(acc_turno) + v2 · relu(acc_rival) + c)
//! La primera capa se guarda en enteros para que la actualización incremental
//! sea exacta: el acumulador de una posición se obtiene del de la posición
//! evaluada antes en el mismo ply o en el ply anterior, sumando y restando solo
//! las casillas que cambian (se comparan los bitboards; no hace falta conocer
//! la jugada).
//!
//! EXP-N13-001 (desde 3.5.2): toda la inferencia es entera. Primera capa × QA en `i16`
//! (antes × 4096 en `i32`), capa de salida × QB en `i16` con la suma en `i32`
//! (antes `f32`, una suma encadenada que el compilador no puede vectorizar).
//! Los bucles son sumas y productos de `i16` que se compilan a SSE2. Al cargar
//! la red se comprueba que nada puede desbordar con hasta 32 piezas; con más
//! (solo posible con un FEN artificial) se usa un camino ancho en `i64`.
use crate::board::Board;
use crate::types::Color;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

pub const MAX_H: usize = 256;
const QA: i32 = 1024;
const QB: i32 = 1024;
/// Bits de la parte fraccionaria al pasar la suma entera a centipeones.
const OUT_SHIFT: u32 = 36;
/// Con más casillas distintas que esto, recalcular entero es igual de barato.
const MAX_DIFF: u32 = 12;

struct Net {
    h: usize,
    w1: Vec<i16>, // 768 filas de H, pesos × QA
    b1: Vec<i16>,
    v1: Vec<i16>, // pesos × QB
    v2: Vec<i16>,
    /// centipeones = (suma · mul + add) >> OUT_SHIFT, con la suma en unidades de 1/(QA·QB).
    mul: i64,
    add: i64,
}

static NET: OnceLock<Net> = OnceLock::new();
/// EXP-NNUE-002: la red va dentro del ejecutable y es la evaluación por defecto.
/// `UseNNUE=false` vuelve a la evaluación clásica; `EvalFile` (antes de la
/// primera búsqueda) sustituye la red embebida por otra.
static WANTED: AtomicBool = AtomicBool::new(true);
static EMBEDDED: &[u8] = include_bytes!("../nnue/default.nnue");

#[inline]
fn net() -> &'static Net {
    NET.get_or_init(|| parse(EMBEDDED).expect("red embebida inválida"))
}

/// Carga la red (una sola vez por proceso). Formato de `dual/nn_proto.py`.
pub fn load(path: &str) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("EvalFile {path}: {e}"))?;
    NET.set(parse(&bytes)?).map_err(|_| "EvalFile: la red ya está en uso en este proceso".to_string())
}

fn parse(bytes: &[u8]) -> Result<Net, String> {
    if bytes.len() < 16 || &bytes[..8] != b"FRNN0001" {
        return Err("EvalFile: cabecera desconocida".into());
    }
    let h = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let scale = f32::from_le_bytes(bytes[12..16].try_into().unwrap());
    let need = 16 + 4 * (768 * h + 3 * h + 1);
    if h == 0 || h > MAX_H || bytes.len() != need {
        return Err(format!("EvalFile: tamaño {} y H {h} no cuadran", bytes.len()));
    }
    let f: Vec<f32> = bytes[16..].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
    let (w1, rest) = f.split_at(768 * h);
    let (b1, rest) = rest.split_at(h);
    let (v1, rest) = rest.split_at(h);
    let (v2, rest) = rest.split_at(h);
    let quant = |xs: &[f32], q: i32| -> Result<Vec<i16>, String> {
        xs.iter()
            .map(|x| {
                let r = (*x as f64 * q as f64).round();
                if r.abs() > i16::MAX as f64 {
                    Err("EvalFile: peso fuera de rango para la aritmética entera".to_string())
                } else {
                    Ok(r as i16)
                }
            })
            .collect()
    };
    let (w1, b1, v1, v2) = (quant(w1, QA)?, quant(b1, QA)?, quant(v1, QB)?, quant(v2, QB)?);
    // Cotas rigurosas con hasta 32 piezas (una entrada activa por pieza y vista):
    // |acumulador| <= |sesgo| + suma de los 32 mayores |pesos| de la neurona, y
    // |suma de salida| <= suma de (|v1| + |v2|) · cota del acumulador.
    let mut out_bound = 0i64;
    let mut column = vec![0i64; 768];
    for j in 0..h {
        for (f, x) in column.iter_mut().enumerate() {
            *x = (w1[f * h + j] as i64).abs();
        }
        column.sort_unstable_by(|a, b| b.cmp(a));
        let bound = (b1[j] as i64).abs() + column[..32].iter().sum::<i64>();
        if bound > i16::MAX as i64 {
            return Err("EvalFile: la primera capa no cabe en acumuladores de 16 bits".into());
        }
        out_bound += ((v1[j] as i64).abs() + (v2[j] as i64).abs()) * bound;
    }
    if out_bound > i32::MAX as i64 {
        return Err("EvalFile: la capa de salida no cabe en una suma de 32 bits".into());
    }
    let unit = (1u64 << OUT_SHIFT) as f64;
    let net = Net {
        h,
        w1,
        b1,
        v1,
        v2,
        mul: (scale as f64 * unit / (QA as f64 * QB as f64)).round() as i64,
        add: (rest[0] as f64 * scale as f64 * unit).round() as i64 + (1i64 << (OUT_SHIFT - 1)),
    };
    Ok(net)
}

pub fn set_wanted(on: bool) {
    WANTED.store(on, Ordering::Relaxed);
}

/// La red se usa salvo que se pida la evaluación clásica (`UseNNUE=false`).
#[inline]
pub fn active() -> bool {
    WANTED.load(Ordering::Relaxed)
}

/// Acumuladores de una posición: vista de las blancas y vista de las negras.
#[derive(Clone)]
pub struct Acc {
    valid: bool,
    pieces: [[u64; 6]; 2],
    a: [[i16; MAX_H]; 2],
}

impl Acc {
    fn empty() -> Acc {
        Acc { valid: false, pieces: [[0; 6]; 2], a: [[0; MAX_H]; 2] }
    }
}

/// Una entrada por ply (se reserva solo cuando la red está activa).
pub struct AccStack {
    e: Vec<Acc>,
}

impl AccStack {
    pub fn new(plies: usize) -> AccStack {
        AccStack { e: if active() { vec![Acc::empty(); plies] } else { Vec::new() } }
    }
}

/// Fila de la primera capa de (color, pieza, casilla) para la vista `view`.
#[inline]
fn row(net: &Net, view: usize, color: usize, pt: usize, sq: usize) -> &[i16] {
    let own = color == view;
    let s = if view == 0 { sq } else { sq ^ 56 };
    let f = (pt + if own { 0 } else { 6 }) * 64 + s;
    &net.w1[f * net.h..][..net.h]
}

fn refresh(net: &Net, board: &Board, acc: &mut Acc) {
    let h = net.h;
    for view in 0..2 {
        acc.a[view][..h].copy_from_slice(&net.b1);
        for color in 0..2 {
            for pt in 0..6 {
                let mut bb = board.pieces[color][pt];
                while bb != 0 {
                    let sq = bb.trailing_zeros() as usize;
                    bb &= bb - 1;
                    for (a, w) in acc.a[view][..h].iter_mut().zip(row(net, view, color, pt, sq)) {
                        *a = a.wrapping_add(*w);
                    }
                }
            }
        }
    }
    acc.pieces = board.pieces;
    acc.valid = true;
}

#[inline]
fn diff(acc: &Acc, board: &Board) -> u32 {
    if !acc.valid {
        return u32::MAX;
    }
    let mut d = 0;
    for color in 0..2 {
        for pt in 0..6 {
            d += (acc.pieces[color][pt] ^ board.pieces[color][pt]).count_ones();
        }
    }
    d
}

/// Lleva `acc` (válido para otras piezas) a la posición `board`.
fn update(net: &Net, board: &Board, acc: &mut Acc) {
    let h = net.h;
    for color in 0..2 {
        for pt in 0..6 {
            let old = acc.pieces[color][pt];
            let new = board.pieces[color][pt];
            let mut gone = old & !new;
            while gone != 0 {
                let sq = gone.trailing_zeros() as usize;
                gone &= gone - 1;
                for view in 0..2 {
                    for (a, w) in acc.a[view][..h].iter_mut().zip(row(net, view, color, pt, sq)) {
                        *a = a.wrapping_sub(*w);
                    }
                }
            }
            let mut come = new & !old;
            while come != 0 {
                let sq = come.trailing_zeros() as usize;
                come &= come - 1;
                for view in 0..2 {
                    for (a, w) in acc.a[view][..h].iter_mut().zip(row(net, view, color, pt, sq)) {
                        *a = a.wrapping_add(*w);
                    }
                }
            }
        }
    }
    acc.pieces = board.pieces;
}

/// Suma de v · relu(a): productos de `i16` acumulados en `i32` (no desborda:
/// cota comprobada al cargar la red).
#[inline]
fn dot_relu(v: &[i16], a: &[i16]) -> i32 {
    let mut s = 0i32;
    for (x, y) in v.iter().zip(a) {
        s = s.wrapping_add(*x as i32 * (*y).max(0) as i32);
    }
    s
}

#[inline]
fn output(net: &Net, board: &Board, acc: &Acc) -> i32 {
    let h = net.h;
    let (us, them) = if board.side_to_move == Color::White { (0, 1) } else { (1, 0) };
    let sum = dot_relu(&net.v1[..h], &acc.a[us][..h]).wrapping_add(dot_relu(&net.v2[..h], &acc.a[them][..h]));
    (((sum as i64 * net.mul + net.add) >> OUT_SHIFT) as i32).clamp(-10_000, 10_000)
}

/// Camino ancho, sin acumuladores de 16 bits: para posiciones con más de 32
/// piezas (un FEN artificial), donde las cotas de la carga no valen.
fn evaluate_wide(net: &Net, board: &Board) -> i32 {
    let h = net.h;
    let (us, them) = if board.side_to_move == Color::White { (0, 1) } else { (1, 0) };
    let mut sum = 0i128;
    for (view, v) in [(us, &net.v1), (them, &net.v2)] {
        let mut a: Vec<i64> = net.b1.iter().map(|x| *x as i64).collect();
        for color in 0..2 {
            for pt in 0..6 {
                let mut bb = board.pieces[color][pt];
                while bb != 0 {
                    let sq = bb.trailing_zeros() as usize;
                    bb &= bb - 1;
                    for (x, w) in a.iter_mut().zip(row(net, view, color, pt, sq)) {
                        *x += *w as i64;
                    }
                }
            }
        }
        for i in 0..h {
            sum += (v[i] as i64 * a[i].max(0)) as i128;
        }
    }
    ((sum * net.mul as i128 + net.add as i128) >> OUT_SHIFT).clamp(-10_000, 10_000) as i32
}

/// Valor de la red recalculando todo (referencia; comando `eval`).
pub fn evaluate(board: &Board) -> i32 {
    let net = net();
    if board.occupancy().count_ones() > 32 {
        return evaluate_wide(net, board);
    }
    let mut acc = Acc::empty();
    refresh(net, board, &mut acc);
    output(net, board, &acc)
}

/// Valor de la red para el nodo de `ply`, reutilizando acumuladores.
pub fn evaluate_at(board: &Board, stack: &mut AccStack, ply: usize) -> i32 {
    let net = net();
    if ply >= stack.e.len() || board.occupancy().count_ones() > 32 {
        return evaluate(board);
    }
    let same = diff(&stack.e[ply], board);
    let parent = if ply > 0 { diff(&stack.e[ply - 1], board) } else { u32::MAX };
    if parent < same && parent <= MAX_DIFF {
        let (lo, hi) = stack.e.split_at_mut(ply);
        let src = &lo[ply - 1];
        let dst = &mut hi[0];
        dst.pieces = src.pieces;
        dst.valid = true;
        for view in 0..2 {
            dst.a[view][..net.h].copy_from_slice(&src.a[view][..net.h]);
        }
        update(net, board, dst);
    } else if same <= MAX_DIFF {
        update(net, board, &mut stack.e[ply]);
    } else {
        refresh(net, board, &mut stack.e[ply]);
    }
    output(net, board, &stack.e[ply])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movegen::generate_legal_moves;

    /// La evaluación incremental da exactamente lo mismo que recalcular, con
    /// cualquier orden de visita (hijos, hermanos, saltos), en estándar y Chess960.
    #[test]
    fn incremental_matches_refresh() {
        // Con la red embebida.
        let mut stack = AccStack { e: vec![Acc::empty(); 16] };
        let mut pick = 0x9E37_79B9u64;
        let mut checked = 0;
        for start in [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "bqnrkrnb/pppppppp/8/8/8/8/PPPPPPPP/BQNRKRNB w KQkq - 0 1",
            "r3k2r/pPppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPpP/R3K2R w KQkq - 0 1",
        ] {
            let mut line = vec![Board::from_fen(start).unwrap()];
            for step in 0..400 {
                let cur = *line.last().unwrap();
                let ply = (line.len() - 1) % 16;
                assert_eq!(evaluate_at(&cur, &mut stack, ply), evaluate(&cur), "ply {ply} step {step}");
                checked += 1;
                let moves = generate_legal_moves(&cur);
                pick = pick.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                // A veces se retrocede (hermanos), a veces se avanza.
                if moves.is_empty() || ((pick >> 33) % 4 == 0 && line.len() > 1) {
                    line.pop();
                } else {
                    line.push(cur.make_move(moves[((pick >> 20) as usize) % moves.len()]));
                }
                if line.is_empty() {
                    line.push(Board::from_fen(start).unwrap());
                }
            }
        }
        assert!(checked > 1000);
    }

    /// Posiciones de partidas al azar desde varias posiciones iniciales
    /// (estándar, Chess960 y una con promociones y enroques).
    fn sample_positions() -> Vec<Board> {
        let mut out = Vec::new();
        let mut pick = 0x2545_F491_4F6C_DD1Du64;
        for start in [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "bqnrkrnb/pppppppp/8/8/8/8/PPPPPPPP/BQNRKRNB w KQkq - 0 1",
            "nrkbbqrn/pppppppp/8/8/8/8/PPPPPPPP/NRKBBQRN w KQkq - 0 1",
            "r3k2r/pPppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPpP/R3K2R w KQkq - 0 1",
        ] {
            for _game in 0..40 {
                let mut cur = Board::from_fen(start).unwrap();
                for _ply in 0..120 {
                    let moves = generate_legal_moves(&cur);
                    if moves.is_empty() {
                        break;
                    }
                    pick = pick.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    cur = cur.make_move(moves[((pick >> 20) as usize) % moves.len()]);
                    out.push(cur);
                }
            }
        }
        out
    }

    /// EXP-N13-001: la inferencia entera da lo mismo que la aritmética anterior
    /// (primera capa × 4096 en `i32`, salida en `f32` sumada en orden) salvo el
    /// redondeo: media <= 0,6 cp y máximo 4 cp. (En posiciones de partidas
    /// reales, 98 % a 1 cp o menos; en estas, de jugadas al azar, 95,8 %: aquí
    /// se exige el 95 %.)
    #[test]
    fn integer_inference_matches_float_reference() {
        let h = u32::from_le_bytes(EMBEDDED[8..12].try_into().unwrap()) as usize;
        let scale = f32::from_le_bytes(EMBEDDED[12..16].try_into().unwrap());
        let f: Vec<f32> = EMBEDDED[16..].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        let q = |x: &f32| (x * 4096.0).round() as i32;
        let w1: Vec<i32> = f[..768 * h].iter().map(q).collect();
        let b1: Vec<i32> = f[768 * h..769 * h].iter().map(q).collect();
        let v1: Vec<f32> = f[769 * h..770 * h].iter().map(|x| x / 4096.0).collect();
        let v2: Vec<f32> = f[770 * h..771 * h].iter().map(|x| x / 4096.0).collect();
        let c = f[771 * h];
        let reference = |board: &Board| -> i32 {
            let mut acc = [b1.clone(), b1.clone()];
            for view in 0..2 {
                for color in 0..2 {
                    for pt in 0..6 {
                        let mut bb = board.pieces[color][pt];
                        while bb != 0 {
                            let sq = bb.trailing_zeros() as usize;
                            bb &= bb - 1;
                            let s = if view == 0 { sq } else { sq ^ 56 };
                            let feat = (pt + if color == view { 0 } else { 6 }) * 64 + s;
                            for i in 0..h {
                                acc[view][i] += w1[feat * h + i];
                            }
                        }
                    }
                }
            }
            let (us, them) = if board.side_to_move == Color::White { (0, 1) } else { (1, 0) };
            let mut out = c;
            for i in 0..h {
                out += v1[i] * acc[us][i].max(0) as f32 + v2[i] * acc[them][i].max(0) as f32;
            }
            ((out * scale).round() as i32).clamp(-10_000, 10_000)
        };
        let positions = sample_positions();
        assert!(positions.len() > 10_000);
        let (mut total, mut within1, mut worst) = (0i64, 0usize, 0i32);
        for board in &positions {
            let d = (evaluate(board) - reference(board)).abs();
            total += d as i64;
            within1 += (d <= 1) as usize;
            worst = worst.max(d);
        }
        let n = positions.len();
        assert!(worst <= 4, "máximo {worst} cp");
        assert!(total as f64 / n as f64 <= 0.6, "media {} cp", total as f64 / n as f64);
        assert!(within1 * 100 >= n * 95, "a 1 cp o menos: {within1} de {n}");
    }

    /// La red no distingue colores: una posición y su reflejo con los colores
    /// cambiados valen exactamente lo mismo para el bando al turno.
    #[test]
    fn color_symmetry_is_exact() {
        let net = net();
        for board in sample_positions() {
            let mut mirrored = board;
            for pt in 0..6 {
                mirrored.pieces[0][pt] = board.pieces[1][pt].swap_bytes();
                mirrored.pieces[1][pt] = board.pieces[0][pt].swap_bytes();
            }
            mirrored.side_to_move = if board.side_to_move == Color::White { Color::Black } else { Color::White };
            let (mut a, mut b) = (Acc::empty(), Acc::empty());
            refresh(net, &board, &mut a);
            refresh(net, &mirrored, &mut b);
            assert_eq!(output(net, &board, &a), output(net, &mirrored, &b), "{}", board.to_fen());
        }
    }

    /// El camino ancho (más de 32 piezas) coincide con el normal donde los dos
    /// valen, y un tablero imposible lleno de piezas no desborda ni cae.
    #[test]
    fn wide_path_matches_and_handles_crowded_boards() {
        let net = net();
        for board in sample_positions().iter().step_by(7) {
            assert_eq!(evaluate_wide(net, board), evaluate(board), "{}", board.to_fen());
        }
        let crowded = Board::from_fen("qqqqkqqq/qqqqqqqq/qqqqqqqq/8/8/QQQQQQQQ/QQQQQQQQ/QQQQKQQQ w - - 0 1").unwrap();
        assert!(crowded.occupancy().count_ones() > 32);
        let mut stack = AccStack { e: vec![Acc::empty(); 4] };
        assert_eq!(evaluate_at(&crowded, &mut stack, 1), evaluate_wide(net, &crowded));
    }
}

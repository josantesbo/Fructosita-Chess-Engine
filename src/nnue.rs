//! EXP-NNUE-001 — PROTOTIPO EXPERIMENTAL (rama `exp-nnue-001`; no forma parte de
//! ninguna versión). Evaluación con una red propia entrenada con datos propios
//! (`dual/nn_proto.py`, `data/gen1`).
//!
//! Red: 768 entradas (pieza × casilla) vistas desde cada bando, una primera capa
//! compartida de H neuronas con ReLU y una salida lineal sobre las 2·H
//! activaciones. Valor en centipeones para el bando al turno:
//!   escala · (v1 · relu(acc_turno) + v2 · relu(acc_rival) + c)
//! La primera capa se guarda en enteros (pesos × 4096) para que la actualización
//! incremental sea exacta: el acumulador de una posición se obtiene del de la
//! posición evaluada antes en el mismo ply o en el ply anterior, sumando y
//! restando solo las casillas que cambian (se comparan los bitboards; no hace
//! falta conocer la jugada). La salida sigue en coma flotante.
use crate::board::Board;
use crate::types::Color;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

pub const MAX_H: usize = 256;
const QA: f32 = 4096.0;
/// Con más casillas distintas que esto, recalcular entero es igual de barato.
const MAX_DIFF: u32 = 12;

struct Net {
    h: usize,
    scale: f32,
    w1: Vec<i32>, // 768 filas de H, pesos × QA
    b1: Vec<i32>,
    v1: Vec<f32>, // ya divididos por QA
    v2: Vec<f32>,
    c: f32,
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
    let q = |x: &f32| (x * QA).round() as i32;
    let net = Net {
        h,
        scale,
        w1: w1.iter().map(q).collect(),
        b1: b1.iter().map(q).collect(),
        v1: v1.iter().map(|x| x / QA).collect(),
        v2: v2.iter().map(|x| x / QA).collect(),
        c: rest[0],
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
    a: [[i32; MAX_H]; 2],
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
fn row(net: &Net, view: usize, color: usize, pt: usize, sq: usize) -> &[i32] {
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
                        *a += *w;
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
                        *a -= *w;
                    }
                }
            }
            let mut come = new & !old;
            while come != 0 {
                let sq = come.trailing_zeros() as usize;
                come &= come - 1;
                for view in 0..2 {
                    for (a, w) in acc.a[view][..h].iter_mut().zip(row(net, view, color, pt, sq)) {
                        *a += *w;
                    }
                }
            }
        }
    }
    acc.pieces = board.pieces;
}

#[inline]
fn output(net: &Net, board: &Board, acc: &Acc) -> i32 {
    let h = net.h;
    let (us, them) = if board.side_to_move == Color::White { (0, 1) } else { (1, 0) };
    let mut out = net.c;
    for i in 0..h {
        out += net.v1[i] * acc.a[us][i].max(0) as f32 + net.v2[i] * acc.a[them][i].max(0) as f32;
    }
    ((out * net.scale).round() as i32).clamp(-10_000, 10_000)
}

/// Valor de la red recalculando todo (referencia; comando `eval`).
pub fn evaluate(board: &Board) -> i32 {
    let net = net();
    let mut acc = Acc::empty();
    refresh(net, board, &mut acc);
    output(net, board, &acc)
}

/// Valor de la red para el nodo de `ply`, reutilizando acumuladores.
pub fn evaluate_at(board: &Board, stack: &mut AccStack, ply: usize) -> i32 {
    let net = net();
    if ply >= stack.e.len() {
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
}

//! Fructosita: motor de ajedrez UCI, desarrollado desde cero en Rust.
//!
//! Uso normal (protocolo UCI por stdin/stdout):
//!     fructosita
//!
//! Modos de depuración por línea de comandos (sin UCI):
//!     fructosita perft <profundidad> ["<fen>"]
//!     fructosita perft 5
//!     fructosita perft 4 "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"
//!     fructosita bench [depth <profundidad>]
//!     fructosita frc <0..959>      (FEN de una posición inicial de Chess960)
//!     fructosita selfplay <plies> [movetime_ms] [threads]
//!         Hace que el motor juegue contra sí mismo N medio-movimientos,
//!         verificando en cada paso que el movimiento elegido es legal.
//!         Sirve como prueba de estabilidad de extremo a extremo (hash,
//!         TT, historial de repetición, búsqueda, y desde Lazy SMP,
//!         concurrencia entre hilos) más allá de perft, que solo valida
//!         la generación de movimientos.

mod bitboard;
mod board;
mod book;
mod chess960;
mod nnue;
#[cfg(test)]
mod chess960_tests;
mod commands;
mod epd;
mod eval;
mod magic;
mod magic_constants;
mod movegen;
mod moves;
mod perft;
mod tune;
mod polyglot_random;
mod search;
mod see;
mod texel;
mod time_management;
mod tt;
mod types;
mod uci;
mod zobrist;

use std::env;

/// S3-002: el binario se compila con POPCNT por hardware (ver `.cargo/config.toml`).
/// Todo x86-64 desde 2008 lo tiene; en uno anterior se avisa en vez de fallar
/// con una instrucción ilegal.
#[cfg(all(target_arch = "x86_64", target_feature = "popcnt"))]
fn require_popcnt() {
    // CPUID hoja 1, ECX bit 23.
    let has = (std::arch::x86_64::__cpuid(1).ecx >> 23) & 1 == 1;
    if !has {
        eprintln!("Fructosita: esta compilación necesita una CPU con POPCNT (x86-64 de 2008 o posterior).");
        std::process::exit(1);
    }
}

#[cfg(not(all(target_arch = "x86_64", target_feature = "popcnt")))]
fn require_popcnt() {}

fn main() {
    require_popcnt();
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("perft") => commands::run_cli_perft(&args[2..]),
        Some("bench") => commands::run_bench(&args[2..]),
        Some("epd") => commands::run_epd(&args[2..]),
        Some("texel-extract") => commands::run_texel_extract(&args[2..]),
        Some("texel-tune") => commands::run_texel_tune(&args[2..]),
        Some("texel-error") => commands::run_texel_error(&args[2..]),
        Some("selfplay") => commands::run_selfplay(&args[2..]),
        Some("bench-attacks") => commands::run_bench_attacks(),
        Some("frc") => {
            // FEN de la posición inicial Chess960 número N (Scharnagl, 0..959).
            match args.get(2).and_then(|s| s.parse().ok()).and_then(chess960::start_fen) {
                Some(fen) => println!("{fen}"),
                None => eprintln!("uso: fructosita frc <0..959>"),
            }
        }
        _ => uci::run(),
    }
}

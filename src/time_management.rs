//! Gestión determinista de tiempo para comandos UCI `go`.
//!
//! Este módulo calcula presupuestos relativos en milisegundos. No consulta el
//! reloj de pared ni crea `Instant`; esa conversión queda en el punto de
//! integración UCI para que la lógica sea pura y testeable.

use crate::types::Color;

// S4-002: jugadas restantes supuestas = `tune::TM_MOVES_TO_GO` (30).
// CLOCK-E1. Reserva de reloj. Antes 50 ms.
//
// El valor se DERIVA de la medición; no se ha barrido ninguna alternativa ni se
// ha elegido ganador por Elo. Ver analysis/hallazgo-gestion-de-tiempo.md.
//
// Lo que la reserva tiene que absorber es el sobrepaso del plazo duro medido de
// extremo a extremo por el árbitro (viaje por la tubería, escritura de
// `bestmove`, planificación del SO), que el motor no contabiliza:
//
//   - sobrepasos en las 4 partidas perdidas por tiempo del corpus de screening:
//     +101, +103, +111 y +132 ms;
//   - sondeo directo en máquina en reposo, 75 medidas: +7 ms sistemático,
//     máximo +68 ms.
//
// 250 ms cubre el mayor sobrepaso observado (132 ms) con factor 1,9x. El coste
// es que esos 250 ms nunca se gastan: 1,6% del presupuesto total de una partida
// de 60 jugadas a 10+0.1, y 0,14% a 120+1.
const CLOCK_SAFETY_MS: u64 = 250;
const MIN_CLOCK_ALLOCATION_MS: u64 = 1;
const MOVETIME_MARGIN_MS: u64 = 5;
// S4-002: plazo duro = blando × `tune::TM_HARD_X10` / 10 (3,0).
const INCREMENT_NUMERATOR: u64 = 4;
const INCREMENT_DENOMINATOR: u64 = 5;
// TM-01 (reto 24H). Umbral para EMPEZAR una iteración nueva, en % del
// presupuesto blando de la jugada. `soft_ms` solo se usa en el bucle de
// profundización iterativa como "no empezar otra iteración"; el plazo duro se
// sigue calculando sobre el presupuesto completo (3x), así que el tope de
// tiempo por jugada NO cambia.
//
// El valor se DERIVA de una medición, no se ha barrido ni afinado por Elo: en
// una muestra de 179 jugadas (10+0.1) el 17,8 % del tiempo de reflexión se
// gastaba en iteraciones abortadas por el plazo duro y descartadas. El cociente
// de tiempos entre iteraciones consecutivas medido fue mediana 2,32, p75 3,03,
// p90 4,4. Una iteración empezada antes del 60 % del presupuesto termina antes
// del plazo duro (3x) si su cociente es <= 5 (0,6 x 5 = 3), lo que cubre el p90.
// S4-002: el porcentaje es `tune::TM_START_PCT` (60).

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimeControlInput {
    pub side_to_move: Color,
    pub wtime_ms: Option<u64>,
    pub btime_ms: Option<u64>,
    pub winc_ms: Option<u64>,
    pub binc_ms: Option<u64>,
    pub movestogo: Option<u64>,
    pub movetime_ms: Option<u64>,
    pub depth: Option<i32>,
    pub infinite: bool,
    pub ponder: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeAllocationReason {
    MoveTime,
    Clock,
    DepthOnly,
    InfiniteOrPonder,
    NoClock,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimeAllocation {
    pub soft_ms: Option<u64>,
    pub hard_ms: Option<u64>,
    pub reason: TimeAllocationReason,
}

pub fn allocate_time(input: TimeControlInput) -> TimeAllocation {
    if input.infinite || input.ponder {
        return no_deadline(TimeAllocationReason::InfiniteOrPonder);
    }

    if let Some(movetime_ms) = input.movetime_ms {
        let soft_ms = movetime_ms
            .saturating_sub(MOVETIME_MARGIN_MS)
            .max(1)
            .min(movetime_ms);
        return TimeAllocation {
            soft_ms: Some(soft_ms),
            hard_ms: Some(movetime_ms),
            reason: TimeAllocationReason::MoveTime,
        };
    }

    let (time_left_ms, increment_ms) = match input.side_to_move {
        Color::White => (input.wtime_ms, input.winc_ms.unwrap_or(0)),
        Color::Black => (input.btime_ms, input.binc_ms.unwrap_or(0)),
    };

    if let Some(time_left_ms) = time_left_ms {
        return allocate_clock_time(time_left_ms, increment_ms, input.movestogo);
    }

    if input.depth.is_some() {
        return no_deadline(TimeAllocationReason::DepthOnly);
    }

    no_deadline(TimeAllocationReason::NoClock)
}

fn allocate_clock_time(
    time_left_ms: u64,
    increment_ms: u64,
    movestogo: Option<u64>,
) -> TimeAllocation {
    let reserve_ms = CLOCK_SAFETY_MS.min(time_left_ms.saturating_sub(MIN_CLOCK_ALLOCATION_MS));
    let usable_ms = time_left_ms.saturating_sub(reserve_ms);
    let moves_left = movestogo.unwrap_or(crate::tune::get(crate::tune::TM_MOVES_TO_GO) as u64).max(1);
    let base_ms = usable_ms / moves_left;
    let increment_budget_ms = increment_ms
        .saturating_mul(INCREMENT_NUMERATOR)
        .checked_div(INCREMENT_DENOMINATOR)
        .unwrap_or(0);
    let soft_ms = if usable_ms == 0 {
        0
    } else {
        base_ms
            .saturating_add(increment_budget_ms)
            .clamp(MIN_CLOCK_ALLOCATION_MS, usable_ms)
    };
    let hard_ms = (soft_ms.saturating_mul(crate::tune::get(crate::tune::TM_HARD_X10) as u64) / 10)
        .min(usable_ms)
        .min(short_period_cap(usable_ms, movestogo))
        .max(soft_ms);
    // TM-01: el plazo blando que se devuelve es el umbral de inicio de
    // iteración. Nunca 0 si había presupuesto (se completa al menos una
    // iteración en cualquier caso) y nunca por encima del plazo duro.
    let iteration_start_ms = if soft_ms == 0 {
        0
    } else {
        (soft_ms * crate::tune::get(crate::tune::TM_START_PCT) as u64 / 100)
            .max(MIN_CLOCK_ALLOCATION_MS)
            .min(hard_ms)
    };

    TimeAllocation {
        soft_ms: Some(iteration_start_ms),
        hard_ms: Some(hard_ms),
        reason: TimeAllocationReason::Clock,
    }
}

// FIX-351: con pocas jugadas hasta el control (`movestogo` < 8) el plazo duro
// de 3,2 x blando llegaba a todo el reloj (con 2 jugadas, las dos partes) y la
// última jugada del periodo se quedaba sin tiempo. Tope: 4/(m+3) del reloj
// utilizable (m=2: 80 %, m=4: 57 %, m=7: 40 %); con m >= 8 no cambia nada, y
// sin `movestogo` tampoco.
fn short_period_cap(usable_ms: u64, movestogo: Option<u64>) -> u64 {
    match movestogo {
        Some(m) if (2..8).contains(&m) => usable_ms.saturating_mul(4) / (m + 3),
        _ => u64::MAX,
    }
}

fn no_deadline(reason: TimeAllocationReason) -> TimeAllocation {
    TimeAllocation {
        soft_ms: None,
        hard_ms: None,
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> TimeControlInput {
        TimeControlInput {
            side_to_move: Color::White,
            wtime_ms: None,
            btime_ms: None,
            winc_ms: None,
            binc_ms: None,
            movestogo: None,
            movetime_ms: None,
            depth: None,
            infinite: false,
            ponder: false,
        }
    }

    /// S4-003: valor vigente de un parámetro de tiempo ajustable.
    fn tm(index: usize) -> u64 {
        crate::tune::get(index) as u64
    }

    fn assert_ordered(allocation: TimeAllocation) {
        if let (Some(soft), Some(hard)) = (allocation.soft_ms, allocation.hard_ms) {
            assert!(hard >= soft);
        }
    }

    #[test]
    fn movetime_1000_keeps_hard_within_command_time() {
        let allocation = allocate_time(TimeControlInput {
            movetime_ms: Some(1000),
            ..base_input()
        });
        assert_eq!(allocation.reason, TimeAllocationReason::MoveTime);
        assert!(allocation.hard_ms.unwrap() <= 1000);
        assert!(allocation.soft_ms.unwrap() <= allocation.hard_ms.unwrap());
        assert!(allocation.soft_ms.unwrap() > 0);
    }

    #[test]
    fn tiny_movetime_does_not_underflow_or_exceed_command_time() {
        for movetime_ms in [1, 5] {
            let allocation = allocate_time(TimeControlInput {
                movetime_ms: Some(movetime_ms),
                ..base_input()
            });
            assert_eq!(allocation.soft_ms, Some(movetime_ms.min(1)));
            assert!(allocation.hard_ms.unwrap() <= movetime_ms);
            assert_ordered(allocation);
        }
    }

    #[test]
    fn clock_with_movestogo_does_not_consume_whole_clock() {
        let allocation = allocate_time(TimeControlInput {
            wtime_ms: Some(60_000),
            winc_ms: Some(0),
            movestogo: Some(30),
            ..base_input()
        });
        assert_eq!(allocation.reason, TimeAllocationReason::Clock);
        assert!(allocation.soft_ms.unwrap() > 0);
        assert!(allocation.hard_ms.unwrap() < 60_000);
        assert_ordered(allocation);
    }

    #[test]
    fn clock_without_movestogo_uses_conservative_estimate_and_increment() {
        let allocation = allocate_time(TimeControlInput {
            wtime_ms: Some(60_000),
            winc_ms: Some(1_000),
            ..base_input()
        });
        // CLOCK-E1: valor esperado actualizado por el cambio de reserva.
        // reserva 50  -> usable 59.950 -> 59.950/30 = 1.998 -> 1.998 + 800 = 2.798
        // reserva 250 -> usable 59.750 -> 59.750/30 = 1.991 -> 1.991 + 800 = 2.791
        // TM-01: el plazo blando devuelto es el 60 % -> 2.791 * 60 / 100 = 1.674;
        // el duro sigue siendo 3 x 2.791 = 8.373.
        // S4-003: con los valores por defecto de `tune` (jugadas restantes, % de inicio, plazo duro).
        let budget = 59_750 / tm(crate::tune::TM_MOVES_TO_GO) + 800;
        assert_eq!(allocation.soft_ms, Some(budget * tm(crate::tune::TM_START_PCT) / 100));
        assert_eq!(allocation.hard_ms, Some(budget * tm(crate::tune::TM_HARD_X10) / 10));
        assert!(allocation.hard_ms.unwrap() < 60_000);
        assert_ordered(allocation);
    }

    #[test]
    fn low_clock_leaves_safety_margin_when_possible() {
        let allocation = allocate_time(TimeControlInput {
            wtime_ms: Some(200),
            winc_ms: Some(0),
            ..base_input()
        });
        assert!(allocation.hard_ms.unwrap() < 200);
        assert!(allocation.soft_ms.unwrap() > 0);
        assert_ordered(allocation);
    }

    #[test]
    fn zero_clock_does_not_panic_or_overflow() {
        let allocation = allocate_time(TimeControlInput {
            wtime_ms: Some(0),
            winc_ms: Some(0),
            ..base_input()
        });
        assert_eq!(allocation.reason, TimeAllocationReason::Clock);
        assert_eq!(allocation.soft_ms, Some(0));
        assert_eq!(allocation.hard_ms, Some(0));
        assert_ordered(allocation);
    }

    #[test]
    fn black_uses_black_clock_and_increment() {
        let allocation = allocate_time(TimeControlInput {
            side_to_move: Color::Black,
            wtime_ms: Some(60_000),
            btime_ms: Some(9_000),
            winc_ms: Some(5_000),
            binc_ms: Some(100),
            movestogo: Some(9),
            ..base_input()
        });
        // CLOCK-E1: valor esperado actualizado por el cambio de reserva.
        // reserva 50  -> usable 8.950 -> 8.950/9 = 994 -> 994 + 80 = 1.074
        // reserva 250 -> usable 8.750 -> 8.750/9 = 972 -> 972 + 80 = 1.052
        // TM-01: 1.052 * 60 / 100 = 631; duro 3 x 1.052 = 3.156.
        assert_eq!(allocation.soft_ms, Some(1_052 * tm(crate::tune::TM_START_PCT) / 100));
        assert_eq!(allocation.hard_ms, Some(1_052 * tm(crate::tune::TM_HARD_X10) / 10));
        assert!(allocation.hard_ms.unwrap() < 9_000);
        assert_ordered(allocation);
    }

    #[test]
    fn short_period_keeps_time_for_the_remaining_moves() {
        for m in 2..8u64 {
            let allocation = allocate_time(TimeControlInput {
                wtime_ms: Some(30_000),
                btime_ms: Some(30_000),
                movestogo: Some(m),
                ..base_input()
            });
            let hard = allocation.hard_ms.unwrap();
            assert!(hard <= 29_750 * 4 / (m + 3), "m={m} hard={hard}");
            assert_ordered(allocation);
        }
        let one = allocate_time(TimeControlInput {
            wtime_ms: Some(30_000),
            btime_ms: Some(30_000),
            movestogo: Some(1),
            ..base_input()
        });
        assert_eq!(one.hard_ms, Some(29_750));
    }

    #[test]
    fn depth_only_has_no_artificial_deadline() {
        let allocation = allocate_time(TimeControlInput {
            depth: Some(5),
            ..base_input()
        });
        assert_eq!(allocation, no_deadline(TimeAllocationReason::DepthOnly));
    }

    #[test]
    fn no_clock_has_stable_no_deadline_result() {
        let allocation = allocate_time(base_input());
        assert_eq!(allocation, no_deadline(TimeAllocationReason::NoClock));
    }

    #[test]
    fn infinite_and_ponder_have_no_artificial_deadline() {
        for input in [
            TimeControlInput {
                infinite: true,
                ..base_input()
            },
            TimeControlInput {
                ponder: true,
                ..base_input()
            },
        ] {
            assert_eq!(
                allocate_time(input),
                no_deadline(TimeAllocationReason::InfiniteOrPonder)
            );
        }
    }

    #[test]
    fn tm01_iteration_start_is_fraction_of_budget_and_hard_is_unchanged() {
        // 10+0.1, 9 s en el reloj: presupuesto = (9.000-250)/30 + 80 = 291 + 80 = 371.
        let allocation = allocate_time(TimeControlInput {
            wtime_ms: Some(9_000),
            winc_ms: Some(100),
            ..base_input()
        });
        let budget = 8_750 / tm(crate::tune::TM_MOVES_TO_GO) + 80;
        assert_eq!(allocation.soft_ms, Some(budget * tm(crate::tune::TM_START_PCT) / 100));
        assert_eq!(allocation.hard_ms, Some(budget * tm(crate::tune::TM_HARD_X10) / 10));
        assert_ordered(allocation);
    }

    #[test]
    fn tm01_tiny_budget_keeps_at_least_one_ms_and_stays_ordered() {
        for wtime in [252, 260, 300, 400] {
            let allocation = allocate_time(TimeControlInput {
                wtime_ms: Some(wtime),
                winc_ms: Some(0),
                ..base_input()
            });
            assert!(allocation.soft_ms.unwrap() >= 1);
            assert_ordered(allocation);
        }
    }

    #[test]
    fn tm01_movetime_is_not_affected() {
        let allocation = allocate_time(TimeControlInput {
            movetime_ms: Some(1000),
            ..base_input()
        });
        assert_eq!(allocation.soft_ms, Some(995));
        assert_eq!(allocation.hard_ms, Some(1000));
    }

    #[test]
    fn same_input_produces_same_allocation() {
        let input = TimeControlInput {
            wtime_ms: Some(60_000),
            winc_ms: Some(1_000),
            movestogo: Some(30),
            ..base_input()
        };
        assert_eq!(allocate_time(input), allocate_time(input));
    }
}

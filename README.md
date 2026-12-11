<p align="center">
  <img src="assets/Fructosita.png" width="360" alt="Fructosita Chess Engine">
</p>

<h1 align="center">Fructosita</h1>

<p align="center">
  <b>An original UCI chess engine written from scratch in Rust</b><br>
  Own neural network · Modern alpha-beta search · Every change measured
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-3.5.2-orange" alt="version">
  <img src="https://img.shields.io/badge/Rust-2021-orange" alt="Rust">
  <img src="https://img.shields.io/badge/protocol-UCI-success" alt="UCI">
  <img src="https://img.shields.io/badge/evaluation-NNUE%20%2B%20HCE-blue" alt="NNUE + HCE">
  <img src="https://img.shields.io/badge/variant-Chess960-blueviolet" alt="Chess960">
  <img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="License">
</p>

---

## About

**Fructosita** is an open-source chess engine written entirely from scratch in **Rust**. It plays standard chess and Chess960. Since 3.5.2 it evaluates positions with its own small neural network, trained only on positions from Fructosita's own games; the handcrafted evaluation is still built in. No code, tables or weights were copied from any other engine: every idea comes from public literature (the Chess Programming Wiki, research papers) and was implemented, tuned and measured specifically for Fructosita.

The project follows one rule, **learn from everyone, copy from no one**, and a second one: **no change is kept without evidence**. Every improvement is tested against its parent, and every version that claims more strength is checked on openings that were never used while developing it.

## The author

Fructosita is created by **Antonio Espinosa**, a **chemist and pharmacobiologist** (*Químico Farmacobiólogo*).
The project started on **July 2, 2026** as a personal challenge: to learn, from zero, how a chess engine thinks.

The name comes from the author's undergraduate thesis on **fructose**. That little molecule became the engine's
identity and its logo: a king merging into a hexagonal ring, where chess meets chemistry.

> *Fructosita nació como un reto personal de un químico farmacobiólogo: aprender desde cero cómo piensa un motor
> de ajedrez. El nombre viene de mi tesis de licenciatura sobre la fructosa.* (Antonio Espinosa)

## Fructosita 3.5.2

Fructosita 3.5.2 evaluates positions with a small neural network of its own, trained only on positions from Fructosita's own games, and computes it with integer arithmetic. The handcrafted evaluation is still there and can be selected. It also handles the clock better with few moves to the control and rejects impossible positions.

### What's new since 3.4.0

**Own neural network**
- 768 inputs (piece and square) seen from each side, one shared layer of 128 neurons and one output. Trained on 20 million positions from the engine's own self-play games in standard chess and Chess960. It uses no weights, data or code from any other engine.
- The network is embedded in the executable, so the engine is still a single file with nothing to install.
- Integer inference: the first layer uses 16-bit integers and the output layer 16-bit integers with 32-bit sums. The compiler turns these loops into SSE2 instructions, which every x86-64 CPU has. When a network is loaded, the engine checks that no sum can overflow with up to 32 pieces; an artificial board with more pieces goes through a 64-bit path.
- The handcrafted evaluation stays: `UseNNUE=false` selects it, and the engine then searches exactly like 3.4.0. It also decides positions where one side has a bare king, because it knows the elementary mates.
- The search is the one from 3.4.0, unchanged.

**Fixes**
- Clock with few moves to the control: with an "N moves in T" control and 2 to 7 moves left, the time for a single move could reach the whole clock. It is now capped at 4/(m+3) of the clock with m moves left (80% with 2, 40% with 7). With 8 or more moves left, and with controls without moves-to-go (increment, fixed time per move), nothing changes.
- Impossible positions: `position fen` now rejects a position with a missing or extra king, or with the side not to move in check. The engine reports it with `info string` and uses the start position, as it already did with a malformed FEN. These positions cannot come up in a game, only when someone pastes them by hand.

### Evidence

I built 3.5.2 in three steps and measured each one against the build before it, so the figures of different steps must not be added together.

*Step 1, the network (floating-point inference) against 3.4.0:*
- Sealed holdout, standard chess: **+47.6 ± 17.2 Elo**, 1,000 games at 10+0.1, no early stop (+406 −270 =324). No time forfeits or illegal moves.
- Sealed Chess960 positions: **+66.8 ± 20.1 Elo**, 1,000 games at 10+0.1 (+479 −289 =232), no incidents.
- During development (SPRT at 5+0.05): the first network (14 million positions) beat the handcrafted evaluation of the same executable by +30.8 ± 16.9 Elo in 1,164 games (+49.9 ± 27.8 in 400 games at equal nodes); the 20 million position network beat the 14 million one by +41.8 ± 19.0 Elo in 710 games.
- The bare-king rule was checked separately for non-regression: 3,196 games at 5+0.05, +5.3 Elo (95% CI −2.8 to +13.4).
- Gauntlet at 10+0.1, 200 games per opponent and mode (3.4.0 in brackets). Standard: +225 vs Cheese 3.3.0 (+158), +193 vs Bobcat 8.0 (+106), −106 vs Critter 1.6a (−151), +298 vs Spike 1.4.2 (+235), +326 vs Daydreamer 2.0.0-pre2 (+326); performance about 3113 (95% CI 3086 to 3141) against about 3064 for 3.4.0, with the CCRL Blitz ratings of Cheese (2959) and Critter (3163) of 2026-11-21. Chess960: +193 (+83), +200 (+160), −173 (−217), +230 (+228), +330 (+207); performance about 3158 (95% CI 3136 to 3181) against about 3096. **Not a CCRL rating.**

*Step 2, the two fixes:*
- Bench signatures did not change: outside the two fixed cases the engine plays the same moves.
- 4 moves in 1 s repeating, Chess960, 300 games: +1.2 ± 24.0 Elo (+67 −66 =167); 40 moves in 10 s repeating, standard, 200 games: +12.2 ± 31.1 Elo (+50 −43 =107). No time forfeits or illegal moves. Both inside the margin of error, so I claim no gain or loss.

*Step 3, integer inference, against the previous build (same network and search):*
- Effect on the evaluation: rounding only. In 420 test positions, 248 give the same value and none differs by more than 2 centipawns. At equal nodes there was no strength difference (380 games, −4.6 ± 26.0 Elo); the gain on the clock comes from 17 to 23% more nodes per second.
- Standard, 10+0.1, development openings, 800 games: +41.9 ± 15.8 Elo (+247 −151 =402).
- Chess960, 10+0.1, development openings, 800 games: +58.8 ± 17.0 Elo (+269 −135 =396).
- **Standard, 10+0.1, new opening set frozen before play, 1,200 games: +43.4 ± 13.5 Elo** (+365 −216 =619).
- **Chess960, 10+0.1, new set frozen before play, 1,200 games: +36.3 ± 13.6 Elo** (+353 −228 =619).
- **Standard, 60+0.6, other lines of the same set, 1,200 games: +33.4 ± 11.2 Elo** (+284 −169 =747).
- **Chess960, 60+0.6, other lines of the same set, 1,200 games: +32.5 ± 12.2 Elo** (+295 −183 =722).
- No time forfeits or illegal moves in the 4,800 games of these four validations.
- Against other engines (10+0.1, one machine): the integer build and the previous one each played 200 games against Critter 1.6a, Cheese 3.3.0 and Bobcat 8.0 in each mode, with the same openings. Difference: **+46 ± 36 Elo in standard chess**; **+13 ± 38 in Chess960**, which this sample cannot tell apart from zero. Not a rating-list figure.
- Estimated rating: CCRL Blitz rates 3.3.0 at **3106** (936 games, list of 2026-12-05); 3.4.0 is not rated yet. Two ways of reading the evidence: the self-play gains since 3.3.0 (+99 Elo), scaled the way earlier self-play gains shrank on that list, give 3171 to 3196; the gauntlet results above, corrected by the gap between my gauntlet and the CCRL rating of 3.3.0, give about 3224. I expect 3.5.2 around **3195** on that list, probably between 3170 and 3225. This is my estimate, **not a CCRL rating**.

### Known limitations

- The network is small and was trained on little data. With floating-point inference it ran about 18% fewer nodes per second than 3.4.0; integer inference brings it back to about the speed of 3.4.0.
- A network with twice the neurons (−75 Elo: slower and no better at evaluating) and one trained on 26 million positions with another method (no gain) were rejected.
- Self-play on one machine at fast controls (up to 60+0.6). I generated the openings myself, so they are not a blind set, and the equal-nodes test of the integer inference was only run in standard chess. None of these figures is a rating on any list.

## Strength

| Version | Measured against | Result | Conditions |
|---|---|---|---|
| 1.3.4 |  | Submitted to **CCRL** |  |
| 1.7.0 | 1.3.4 | **+146 Elo** (95% CI +131 to +162) | 1,400 fresh games |
| 2.0.0 | 1.7.0 | **+239 ± 23 Elo** | 1,000 games, 10+0.1, **sealed holdout openings** |
| 3.0.0 | 2.0.0 | **+68.3 ± 15.3 Elo** (95% CI about +53 to +84) | 1,000 games, 10+0.1, **sealed holdout openings** |
| 3.1.0 | 3.0.0 | **+21.6 ± 14.4 Elo** | 1,000 games, 10+0.1, **sealed holdout openings** |
| 3.2.0 | 3.1.0 | **+62.5 ± 13.9 Elo** | 1,000 games, 10+0.1, **sealed holdout openings** |
| 3.3.0 | 3.2.0 | **+44.0 ± 13.8 Elo** | 1,000 games, 10+0.1, **sealed holdout openings** |
| 3.4.0 | 3.3.0 | **+18.1 ± 13.9 Elo** (standard) | 1,000 games, 10+0.1, **sealed holdout openings** |
| 3.4.0 | first Chess960 build | **+59.3 ± 15.3 Elo** (Chess960) | 1,000 games, 10+0.1, **sealed Chess960 positions** |
| 3.5.2 | 3.4.0 | own network: **+47.6 ± 17.2 Elo** standard, **+66.8 ± 20.1** Chess960 | 1,000 games per mode, 10+0.1, **sealed openings** |
| 3.5.2 | same network, floating point | integer inference: **+33.4 ± 11.2 Elo** standard, **+32.5 ± 12.2** Chess960 | 1,200 games per mode, 60+0.6, openings frozen before play |

Self-play Elo overstates the gap seen in rating lists; independent ratings (CCRL) are the reference. CCRL Blitz, list of 2026-12-05: 2.0.0 **2926**, 3.0.0 **3021**, 3.3.0 **3106**.

## Features

**Search**
- Principal Variation Search, iterative deepening, aspiration windows
- Transposition table: lock-less, 16-byte entries, prefetch; TT move tried before move generation; a good move is kept when only an upper bound is stored
- Null-move pruning (adaptive), reverse futility, futility, razoring, ProbCut, late-move pruning, SEE pruning
- Logarithmic late-move reductions (also guided by the move's history), internal iterative reductions, check and **singular extensions**
- History and continuation history (with a malus for quiet moves tried before the cutoff), killers, **static-evaluation correction history** keyed by pawns and by each side's piece placement
- Move history that knows whether the piece leaves or lands on an attacked square
- Search statistics **persist between moves** (history, correction and evaluation caches)
- Lazy SMP, time management with panic time on score drops

**Evaluation**
- **Own neural network**: 768 inputs (piece and square) seen from each side, a shared layer of 128 neurons and one output, trained on 20 million positions from Fructosita's own self-play games (standard chess and Chess960)
- The network is embedded in the executable; it is computed with 16-bit integers (SSE2) and the engine checks at load time that no sum can overflow
- The handcrafted, Texel-tuned evaluation is still built in: `UseNNUE=false` selects it, and it decides positions where one side has a bare king

**Engine**
- UCI: `Hash`, `Threads`, `OwnBook`, `BookFile`, `Clear Hash`, `UCI_Chess960`, `UseNNUE`, `EvalFile`, `go infinite/ponder/nodes/depth/movetime`
- **Chess960** (Fischer Random) in the same executable: X-FEN and Shredder-FEN, castling with any king and rook placement
- Polyglot opening book support
- Built-in tools: `perft`, `bench`, EPD test harness, Texel tuner, `frc N` (Chess960 start positions)
- Release executable built with profile-guided optimisation and the C runtime linked in (no Visual C++ redistributable needed)

## Usage

Fructosita is a UCI engine: load the executable in any UCI GUI (Arena, Cute Chess, Banksia GUI, ChessBase, ...).
It identifies itself as `id name Fructosita 3.5.2`.

| Option | Default | Notes |
|---|---|---|
| `Hash` | 64 | MB |
| `Threads` | 1 | Lazy SMP |
| `OwnBook` | true | Only used when `BookFile` is set (Polyglot book); no file, no book |
| `BookFile` | empty | Path of a Polyglot book |
| `UCI_Chess960` | false | Chess960 notation (castling as king takes rook); GUIs set it automatically |
| `UseNNUE` | true | `true`: neural network; `false`: handcrafted evaluation (search identical to 3.4.0) |
| `EvalFile` | empty | Optional network file in Fructosita's format instead of the embedded one |
| `Clear Hash` |  | Button |

Other options (`RfpMargin`, `LmrBase`, ...) are internal search parameters exposed for testing and tuning; leave them at their defaults.

```
fructosita.exe              # UCI mode
fructosita.exe bench        # deterministic benchmark (node count and signature)
fructosita.exe perft 5      # move-generator self-check
```

`fructosita.exe bench depth 12` ends with `bench signature b5c4a03b019148fd`.

### Chess960

- Standard `UCI_Chess960` option; positions in X-FEN (`KQkq` = outermost rook) or Shredder-FEN (`HAha`, file letters).
- With the option on, castling is sent and read as king to rook square (`e1h1`); with it off and a standard position, as usual (`e1g1`).
- `fructosita.exe frc N` prints start position N (0 to 959, Scharnagl numbering; 518 is the standard position).

## Building

```
cargo build --release --locked
cargo test --release --locked
```

The binary is written to `target/release/fructosita(.exe)`. Requires a recent stable Rust toolchain.

`.cargo/config.toml` enables POPCNT and links the C runtime statically. The executable attached to the release is built with profile-guided optimisation; the profile (`fructosita-3.5.2.profdata`) is attached too. A plain `cargo build` plays exactly the same moves, a few percent slower.

## Requirements

Windows x64 and a CPU with POPCNT (a processor that supports the POPCNT instruction). On a CPU without POPCNT the engine prints a message and exits.

## Version history

See the **Releases** page for binaries, source archives and SHA-256 checksums of every published version, and
`CHANGELOG.md` for the complete list of internal steps and their measurements.

## Security

Fructosita is a local engine and does not process network input. Opening books, EPD and PGN files from unknown
sources should still be treated as untrusted. See [`SECURITY.md`](SECURITY.md).

## License

GPL-3.0-or-later. See [`LICENSE`](LICENSE). © 2026 Antonio Espinosa.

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

**Fructosita** is an open-source chess engine written entirely from scratch in **Rust**. It plays standard chess and Chess960. Since 3.5.0 it evaluates positions with its own small neural network, trained only on positions from Fructosita's own games; the handcrafted evaluation is still built in. No code, tables or weights were copied from any other engine: every idea comes from public literature (the Chess Programming Wiki, research papers) and was implemented, tuned and measured specifically for Fructosita.

The project follows one rule, **learn from everyone, copy from no one**, and a second one: **no change is kept without evidence**. Every improvement is tested against its parent, and every version that claims more strength is checked on openings that were never used while developing it.

## The author

Fructosita is created by **Antonio Espinosa**, a **chemist and pharmacobiologist** (*Químico Farmacobiólogo*).
The project started on **July 2, 2026** as a personal challenge: to learn, from zero, how a chess engine thinks.

The name comes from the author's undergraduate thesis on **fructose**. That little molecule became the engine's
identity and its logo: a king merging into a hexagonal ring, where chess meets chemistry.

> *Fructosita nació como un reto personal de un químico farmacobiólogo: aprender desde cero cómo piensa un motor
> de ajedrez. El nombre viene de mi tesis de licenciatura sobre la fructosa.* (Antonio Espinosa)

## Fructosita 3.5.2

Fructosita 3.5.2 computes its network with integer arithmetic: 17 to 23% more nodes per second, with the same network and the same search.

### What's new since 3.5.1

- Integer inference: the first network layer now uses 16-bit integers (before, 32-bit) and the output layer uses 16-bit integers with 32-bit sums (before, floating point). The compiler turns these loops into SSE2 instructions, which every x86-64 CPU has. When a network is loaded, the engine checks that no sum can overflow with up to 32 pieces; an artificial board with more pieces goes through a 64-bit path.
- Unchanged: the network (the same file as in 3.5.0 and 3.5.1), the search, the handcrafted evaluation, the rules, the UCI options and the time management.
- Effect on the evaluation: rounding only. In 420 test positions, 248 give the same value as 3.5.1 and none differs by more than 2 centipawns. At equal nodes there was no strength difference (380 games, −4.6 ± 26.0 Elo), so the gain on the clock comes from speed.

### Evidence

- Self-play against the 3.5.1 executable on the same machine. Each test uses different openings or a different clock, so the results must not be added together.
- Standard, 10+0.1, development openings, 800 games: +41.9 ± 15.8 Elo (+247 −151 =402).
- Chess960, 10+0.1, development openings, 800 games: +58.8 ± 17.0 Elo (+269 −135 =396).
- **Standard, 10+0.1, new opening set frozen before play, 1,200 games: +43.4 ± 13.5 Elo** (+365 −216 =619).
- **Chess960, 10+0.1, new set frozen before play, 1,200 games: +36.3 ± 13.6 Elo** (+353 −228 =619).
- **Standard, 60+0.6, other lines of the same set, 1,200 games: +33.4 ± 11.2 Elo** (+284 −169 =747).
- **Chess960, 60+0.6, other lines of the same set, 1,200 games: +32.5 ± 12.2 Elo** (+295 −183 =722).
- No time forfeits or illegal moves in the 4,800 games of the four validations.
- Against other engines (2026-10-18, 10+0.1, one machine): a pre-release build of 3.5.2 that plays identically and 3.5.1 each played 200 games against Critter 1.6a, Cheese 3.3.0 and Bobcat 8.0 in each mode, with the same openings. Difference over 3.5.1 against the same opponents: **+46 ± 36 Elo in standard chess**; **+13 ± 38 in Chess960**, which this sample cannot tell apart from zero. Not a rating-list figure.

### Known limitations

- Self-play on one machine at fast controls (up to 60+0.6). I generated the openings myself, so they are not a blind set, and the equal-nodes test was only run in standard chess. None of these figures is a rating on any list.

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
| 3.5.0 | 3.4.0 | **+47.6 ± 17.2 Elo** standard, **+66.8 ± 20.1** Chess960 | 1,000 games per mode, 10+0.1, **sealed openings** |
| 3.5.1 | 3.5.0 | same play (identical bench); no strength claim |  |
| 3.5.2 | 3.5.1 | **+33.4 ± 11.2 Elo** standard, **+32.5 ± 12.2** Chess960 | 1,200 games per mode, 60+0.6, openings frozen before play |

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

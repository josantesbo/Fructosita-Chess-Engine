# Changelog

## 3.5.2: Integer network inference, 17 to 23% more nodes per second (2026-12-10)

- Integer inference: the first network layer now uses 16-bit integers (before, 32-bit) and the output layer uses 16-bit integers with 32-bit sums (before, floating point). The compiler turns these loops into SSE2 instructions, which every x86-64 CPU has. When a network is loaded, the engine checks that no sum can overflow with up to 32 pieces; an artificial board with more pieces goes through a 64-bit path.
- Unchanged: the network (the same file as in 3.5.0 and 3.5.1), the search, the handcrafted evaluation, the rules, the UCI options and the time management.
- Effect on the evaluation: rounding only. In 420 test positions, 248 give the same value as 3.5.1 and none differs by more than 2 centipawns. At equal nodes there was no strength difference (380 games, −4.6 ± 26.0 Elo), so the gain on the clock comes from speed.

Evidence:

- Self-play against the 3.5.1 executable on the same machine. Each test uses different openings or a different clock, so the results must not be added together.
- Standard, 10+0.1, development openings, 800 games: +41.9 ± 15.8 Elo (+247 −151 =402).
- Chess960, 10+0.1, development openings, 800 games: +58.8 ± 17.0 Elo (+269 −135 =396).
- **Standard, 10+0.1, new opening set frozen before play, 1,200 games: +43.4 ± 13.5 Elo** (+365 −216 =619).
- **Chess960, 10+0.1, new set frozen before play, 1,200 games: +36.3 ± 13.6 Elo** (+353 −228 =619).
- **Standard, 60+0.6, other lines of the same set, 1,200 games: +33.4 ± 11.2 Elo** (+284 −169 =747).
- **Chess960, 60+0.6, other lines of the same set, 1,200 games: +32.5 ± 12.2 Elo** (+295 −183 =722).
- No time forfeits or illegal moves in the 4,800 games of the four validations.
- Against other engines (2026-10-18, 10+0.1, one machine): a pre-release build of 3.5.2 that plays identically and 3.5.1 each played 200 games against Critter 1.6a, Cheese 3.3.0 and Bobcat 8.0 in each mode, with the same openings. Difference over 3.5.1 against the same opponents: **+46 ± 36 Elo in standard chess**; **+13 ± 38 in Chess960**, which this sample cannot tell apart from zero. Not a rating-list figure.

Known limitations:

- Self-play on one machine at fast controls (up to 60+0.6). I generated the openings myself, so they are not a blind set, and the equal-nodes test was only run in standard chess. None of these figures is a rating on any list.

Bench signatures: depth 10 `b5ce8b99ddd841e0`; depth 12 `b5c4a03b019148fd`. Windows x64 and a CPU with POPCNT (a processor that supports the POPCNT instruction). On a CPU without POPCNT the engine prints a message and exits.

## 3.5.1: Two fixes, same strength (2026-12-10)

- Clock with few moves to the control: with an "N moves in T" control and 2 to 7 moves left, the time for a single move could reach the whole clock. It is now capped at 4/(m+3) of the clock with m moves left (80% with 2, 40% with 7). With 8 or more moves left, and with controls without moves-to-go (increment, fixed time per move), nothing changes.
- Impossible positions: `position fen` now rejects a position with a missing or extra king, or with the side not to move in check. The engine reports it with `info string` and uses the start position, as it already did with a malformed FEN. These positions cannot come up in a game, only when someone pastes them by hand.

Evidence:

- Bench signatures at depth 10 and 12 are identical to 3.5.0: outside the two fixed cases the engine plays the same moves.
- 3.5.1 vs 3.5.0, 4 moves in 1 s repeating, Chess960, 300 games: +1.2 ± 24.0 Elo (+67 −66 =167), no time forfeits or illegal moves.
- 3.5.1 vs 3.5.0, 40 moves in 10 s repeating, standard, 200 games: +12.2 ± 31.1 Elo (+50 −43 =107), no time forfeits or illegal moves.
- Both differences are inside the margin of error, so I claim no gain or loss. The strength measurements of 3.5.0 apply to 3.5.1.

Bench signatures: depth 10 `b5ca03d8413841e0`; depth 12 `b5dd3a523db088fd`. Windows x64 and a CPU with POPCNT (a processor that supports the POPCNT instruction). On a CPU without POPCNT the engine prints a message and exits.

## 3.5.0: Evaluation by its own neural network (2026-12-10)

- Own neural network: 768 inputs (piece and square) seen from each side, one shared layer of 128 neurons and one output. Trained on 20 million positions from the engine's own self-play games in standard chess and Chess960. It uses no weights, data or code from any other engine.
- The network is embedded in the executable, so the engine is still a single file with nothing to install.
- The handcrafted evaluation stays: `UseNNUE=false` selects it, and the engine then searches exactly like 3.4.0. It also decides positions where one side has a bare king, because it knows the elementary mates.
- The search is the one from 3.4.0, unchanged.

Evidence:

- Sealed holdout vs 3.4.0, standard chess: **+47.6 ± 17.2 Elo**, 1,000 games at 10+0.1, no early stop (+406 −270 =324). No time forfeits or illegal moves.
- Sealed Chess960 positions vs 3.4.0: **+66.8 ± 20.1 Elo**, 1,000 games at 10+0.1 (+479 −289 =232), no incidents.
- During development (SPRT at 5+0.05): the first network (14 million positions) beat the handcrafted evaluation of the same executable by +30.8 ± 16.9 Elo in 1,164 games (+49.9 ± 27.8 in 400 games at equal nodes); the 20 million position network beat the 14 million one by +41.8 ± 19.0 Elo in 710 games.
- The bare-king rule was checked separately for non-regression: 3,196 games at 5+0.05, +5.3 Elo (95% CI −2.8 to +13.4). The two validations above were played by the build without this rule; the released one adds it and is otherwise identical.
- Gauntlet at 10+0.1, 200 games per opponent and mode (3.4.0 in brackets). Standard: +225 vs Cheese 3.3.0 (+158), +193 vs Bobcat 8.0 (+106), −106 vs Critter 1.6a (−151), +298 vs Spike 1.4.2 (+235), +326 vs Daydreamer 2.0.0-pre2 (+326); performance about 3113 (95% CI 3086 to 3141) against about 3064 for 3.4.0, with the CCRL Blitz ratings of Cheese (2959) and Critter (3163) of 2026-11-21. Chess960: +193 (+83), +200 (+160), −173 (−217), +230 (+228), +330 (+207); performance about 3158 (95% CI 3136 to 3181) against about 3096. **Not a CCRL rating.**

Known limitations:

- The network is small and was trained on little data. It runs about 18% fewer nodes per second than 3.4.0 and still plays better.
- A network with twice the neurons (−75 Elo: slower and no better at evaluating) and one trained on 26 million positions with another method (no gain) were rejected.
- The "moves to go" limitation described for 3.4.0 is still present in 3.5.0.

Bench signatures: depth 10 `b5ca03d8413841e0`; depth 12 `b5dd3a523db088fd`. Windows x64 and a CPU with POPCNT (a processor that supports the POPCNT instruction). On a CPU without POPCNT the engine prints a message and exits.

## 3.4.0: Chess960 in the same executable and a better-ordered search (2026-11-25)

- Chess960: standard UCI option `UCI_Chess960`, positions in X-FEN or Shredder-FEN, castling with any king and rook placement, and `frc N` prints start position N. The rules were checked by perft against two independent references on all 960 start positions and on thousands of test positions without a mismatch, and in more than 4,000 games against itself and other engines without a single illegal move. In standard chess the engine behaves the same with the option on or off.
- Search, both modes: quiet moves tried before the refuting move also lose points in the continuation history; the static evaluation is also corrected by each side's piece placement (before, only by pawns); and the move history distinguishes whether the piece leaves an attacked square and whether it lands on one.
- Profile-guided optimisation and static linking, as in 3.3.0.

Evidence:

- Sealed holdout vs 3.3.0, standard chess: **+18.1 ± 13.9 Elo**, 1,000 games at 10+0.1, no early stop (+266 −214 =520). No time forfeits or illegal moves.
- Sealed Chess960 positions vs the first Chess960 build (3.3.0 search): **+59.3 ± 15.3 Elo**, 1,000 games at 10+0.1 (+344 −175 =481), no incidents. That reference was not built with PGO, so about 8 to 10 Elo of the figure comes from the build.
- During development (SPRT at 5+0.05): continuation-history malus plus piece-placement correction +22.5 ± 13.0 Elo in 1,252 games; threat-aware move history +10.8 ± 8.1 Elo in 3,302 games.
- Gauntlet at 10+0.1, 200 games per opponent and mode. Standard: +158 vs Cheese 3.3.0, +106 vs Bobcat 8.0, −151 vs Critter 1.6a, +235 vs Spike 1.4.2, +326 vs Daydreamer 2.0.0-pre2; performance about 3064 (95% CI 3038 to 3091) with the CCRL Blitz ratings of Cheese (2959) and Critter (3163) of 2026-11-21. Chess960: +83, +160, −217, +228, +207 against the same engines; performance about 3096 (95% CI 3074 to 3118) with the CCRL 40/2 FRC list of 2026-10-04. Short time control on my own hardware: **not a CCRL rating**, and the two lists are different scales.
- Estimated rating: CCRL Blitz rates 3.3.0 at **3114** (840 games, list of 2026-11-21). Adding the gain measured over 3.3.0, I expect 3.4.0 around **3130** on that list. This is my estimate, **not a CCRL rating**.

Known limitations:

- With a "moves to go" time control and two moves left, the engine can spend almost the whole clock on the penultimate move. It does not lose on time (300 games at 40 moves in 10 s, repeating, without incident), but the last move of the control may get very little time.
- Twelve other ideas were tested and rejected in the same stage, including an automatic retune of 32 parameters that played worse.

Bench signatures: depth 10 `b5cb09b5e62201e0`; depth 12 `b5d90d2a54f488fd`. Windows x64 and a CPU with POPCNT (a processor that supports the POPCNT instruction). On a CPU without POPCNT the engine prints a message and exits.

## 3.3.0: Faster evaluation, retuned search, Windows x64 with POPCNT support (2026-11-03)

- Faster evaluation, same results: terms shared by several evaluation features are computed once per position, and everything that depends only on pawns and kings (doubled, isolated and passed pawns, king shield, open files near the king) lives in its own cache. The board keeps occupancy, material and piece-square sums up to date incrementally. Same search tree as 3.2.0 with about 13% less middlegame time.
- Retuned search: 30 parameters tuned together with games (SPSA), 13 of them never tuned before (depth limits of near-leaf pruning, history-reduction thresholds, time allocation). The most visible changes: futility and move-count pruning reach one ply deeper, the base late-move reduction is smaller and move-count pruning starts a little earlier.
- Fix: never two null moves in a row (the second one was scored as a repetition draw without searching).
- Build: profile-guided optimisation (about 6% faster with the same code) and the C runtime linked into the executable, so the Visual C++ redistributable is no longer needed.

Evidence:

- Sealed holdout vs 3.2.0: **+44.0 ± 13.8 Elo**, 1,000 games at 10+0.1, no early stop (+324 −198 =478). No time forfeits or illegal moves.
- During development (SPRT at 5+0.05): speed changes +23.8 ± 12.9 Elo in 1,096 games; retuned search +11.3 ± 8.3 Elo in 3,118 games.
- Gauntlet at 10+0.1 against Cheese 3.3.0, Critter 1.6a and Equinox 3.30, 228 games each, anchored to their CCRL Blitz ratings of 2026-09-26: 3.2.0 about 2975 (95% CI 2929 to 3017), 3.3.0 about 3041 (95% CI 2998 to 3083). Short time control on my own hardware, so this is an estimate and **not a CCRL rating**.

Known limitations:

- With a "moves to go" time control and two moves left, the engine may spend almost the entire clock on the penultimate move.

Bench signatures: depth 10 `b5c4a137e60e39db`; depth 12 `b5eed34762ad6df9`. Windows x64 and a CPU with POPCNT (a processor that supports the POPCNT instruction). On a CPU without POPCNT the engine prints a message and exits.

## 3.2.0: Much faster, slightly better search (2026-10-01)

- Speed with an identical tree (about 23% less time per position): a move is made only after it survives pruning, check squares are computed once per node, the move picker sorts once, the evaluation counts bits with the POPCNT instruction and uses pre-summed tables, and SEE updates the attackers instead of recomputing them.
- Search: the transposition table keeps a position's good move when the new entry is only an upper bound; late-move reductions take the move's history into account; the engine allows one more iteration when the best move has just changed.
- New requirement: a CPU with POPCNT (any x86-64 since 2008). On an older CPU the engine prints a message and exits.

Evidence:

- Sealed holdout vs 3.1.0: **+62.5 ± 13.9 Elo** (95% CI about +48.6 to +76.5), 1,000 games at 10+0.1 (+350 −172 =478). No time forfeits, illegal moves or errors.
- During development, at 5+0.05 with one thread and 64 MB hash: the speed changes passed SPRT with +49.9 ± 19.2 Elo in 526 games, the search changes with +14.7 ± 9.8 Elo in 2,084 games.

Bench signatures: depth 10 `b5c8865adb04a094`; depth 12 `b5d576af5da807d9`. Windows x64 and a CPU with POPCNT (any x86-64 since 2008). On a CPU without POPCNT the engine prints a message and exits.

## 3.1.0: Faster search, same tree (2026-09-30)

- Per-ply search buffers: move lists and other per-node buffers are reused ply by ply instead of being rebuilt. The search tree is identical to 3.0.0 (same bench signatures) and each search takes about 12% less time.
- Fix: a checkmate delivered when the fifty-move counter reaches its limit is now scored as mate, not as a draw.

Evidence:

- Sealed holdout vs 3.0.0: **+21.6 ± 14.4 Elo** (95% CI about +7 to +36), 1,000 games at 10+0.1 on openings that were never used during development (+284 −222 =494). No time forfeits, illegal moves or crashes.
- During development: SPRT vs 3.0.0 at 5+0.05, +24.3 ± 13.4 Elo, H1 accepted after 1,162 games; calibration match at 10+0.1, +20.0 ± 15.7 Elo in 800 games.

Bench signatures: depth 10 `b5c6d136e9144e36`; depth 12 `b5db3356890cf707`. Windows x64.

## 3.0.0: Singular extensions and SPSA-tuned search (2026)

- Singular extensions with multi-cut (internal step 2.4.0, +18.8 ± 14.5 Elo vs its parent).
- Search parameters (LMR, late-move pruning, razoring, delta and SEE pruning, aspiration windows) tuned with SPSA on real games (+12.8 ± 10.2 Elo vs its parent); selected values exposed as UCI `spin` options.
- **+68.3 ± 15.3 Elo vs 2.0.0**, 1,000 games at 10+0.1 on sealed holdout openings; no crashes, illegal moves or time forfeits.
- Bench signatures: depth 10 `b5c6d136e9144e36`; depth 12 `b5db3356890cf707`.

## 2.3.1: Learning search and a sharper king attack (2026)

- Evaluation cache kept between moves (speed only, identical search).
- **+52.5 ± 16.5 Elo vs 2.0.0**, 800 games at 10+0.1 (development openings, calibration match).
- Bench signature at depth 10: `b5c4f767593552bf`.

## 2.3.0: Expanded king attack and positional evaluation (2026)

- Safe checks by piece type and undefended king-zone squares.
- Pawn-push threats and hanging pawns.
- Rook behind a passed pawn and minor piece behind a pawn.
- Pins, rook-on-queen threats, knight value by pawn count.
- Joint re-tuning of the evaluation. SPRT vs parent at 5+0.05: **+31.6 ± 21.7 Elo**.

## 2.2.0: Persistent search statistics (2026)

- History, continuation history and correction history persist between moves instead of being reset at each `go`; `ucinewgame` clears them.
- SPRT vs parent at 5+0.05: **+72 ± 32 Elo** (early stop).

## 2.1.0: Static-evaluation correction history (2026)

- A correction keyed by pawn structure learns how far the static evaluation is from what the search finds, and corrects the evaluation used by pruning and by the quiescence stand-pat.
- SPRT vs parent at 5+0.05: **+17.7 ± 13.8 Elo**.

The 2.1.0 to 2.3.0 results are measured against each parent and must not be added together. The 2.3.1 result vs 2.0.0 is a separate direct match.

## 2.0.0: First major release (2026)

- **+239.2 ± 23.0 Elo vs 1.7.0**, 1,000 games at 10+0.1 on sealed holdout openings prepared before any experiment; no crashes, illegal moves or time forfeits.
- About 30% more nodes per second and 52% less time to depth 12 than 1.7.0.
- Per-thread evaluation cache; per-square PST corrections on top of the file and rank tuning.
- Razoring and ProbCut; panic time after a large score drop between iterations.
- UCI: `go nodes`, `go infinite` and `go ponder` wait for `stop`, `ponderhit`, `Clear Hash`.

## 1.11.0: Piece-square-table refinement (2026)

- Piece-square tables tuned by file and rank. Early-stopped SPRT vs parent: **+91.7 ± 41.2 Elo**.
- Depth-10 bench: 482,000 nodes, signature `b5c444e86376ebbe`.

## 1.10.0: King and pawn evaluation (2026)

- King shield and pawn storm; blocked and free passed pawns. Early-stopped SPRT vs parent: **+81.4 ± 37.0 Elo**.

## 1.9.0: Expanded handcrafted evaluation (2026)

- Endgame knowledge, safe mobility per piece, threats and hanging pieces, knight outposts, Texel tuning. Early-stopped SPRT vs parent: **+93.5 ± 41.9 Elo**.

## 1.8.0: Search and transposition-table speed (2026)

- Lock-less transposition table, TT prefetch, TT move searched before full move generation, lazy move selection. Early-stopped SPRT vs parent: **+45.9 ± 27.2 Elo**.

The 1.8.0 to 1.11.0 results are development estimates against each parent and must not be added together. The 2.0.0 result vs 1.7.0 is a separate direct comparison.

## 1.7.0: Search and king-attack improvements (2026)

- History malus for quiet moves searched before a cutoff.
- Transposition-table probing in quiescence search.
- SEE pruning of clearly losing captures.
- Static evaluation refined with suitable transposition-table information.
- Keeps the evaluation work of the internal 1.6.0 step. Result vs 1.6.0: **+81.9 ± 36.8 Elo**.
- **+146.3 Elo vs the 1.3.4 code line** over 1,400 fresh self-play games.

## 1.6.0: Internal evaluation step (2026)

- King-zone attack evaluation, bishop pair, rooks on open and semi-open files. Result vs parent: **+25.6 ± 19.5 Elo**.

## 1.5.0: Modern search core (2026)

- Logarithmic late-move reductions.
- Adaptive null-move pruning conditioned on static evaluation and depth.
- Aspiration windows around the previous iteration's score.
- Transposition-table aging.
- Time-management guard from the internal 1.4.0 step.
- Result vs 1.4.0: **+52.2 ± 32.6 Elo**. Depth-10 bench: 735,391 nodes, signature `b5c623535b1fc8c7`.

## 1.4.0: Internal step (2026)

- Time management: no new iteration once more than 60% of the soft time budget is used. SPRT vs parent: **+32.8 ± 23.4 Elo**.

## 1.3.4: CCRL edition (2026)

- Public CCRL identity of the engine developed internally as 1.3.3.
- Principal Variation Search, null-move pruning, LMR, futility-family pruning, SEE, continuation history, Lazy SMP, Polyglot support and a handcrafted tapered evaluation.

## 1.2.0

- Lazy SMP.
- Colour-symmetry fix.

## 1.1.0

- Magic bitboards.

## 1.0.0

- First public release, originally named *Aldosa*.

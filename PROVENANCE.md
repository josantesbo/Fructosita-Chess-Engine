# Provenance

Fructosita 3.5.2 is my own work. The engine code, the handcrafted evaluation and its tuned values were written and
measured for this project. No code, weights, tables or training data were taken from other engines. Ideas come
from public sources such as the Chess Programming Wiki and published papers, and were implemented from scratch.

The neural network in `nnue/default.nnue` (SHA-256 `9e015c66ce03fa6baf57bde127f021c9dea6f1f091023348e24c1dda45393020`, the same file since 3.5.0) was trained with the project's own trainer on 20 million positions from Fructosita's own self-play games in standard chess and Chess960. It has 768 inputs per side, 128 hidden neurons and one output, and is embedded in the executable when it is built.

## Release files

- `fructosita-3.5.2-windows-x86_64.exe`: SHA-256 `8f3bd6aac66d38b3abb55b0dc9aab462477d35fb485ff3357ca1cdfc0668e2bf`. It is built with profile-guided optimisation (profile `fructosita-3.5.2.profdata`, attached to the release), so its bytes differ from a plain build, but it plays the same moves.
- Bench signatures of that executable: depth 10 `b5ce8b99ddd841e0`, depth 12 `b5c4a03b019148fd`.

## Rebuilding

`cargo build --release --locked` from this repository gives the same bench signatures as the release executable
(checked on 2026-12-10 with Rust 1.96.1: 110 tests pass, perft 5 = 4,865,609).

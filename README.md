<h1 align="center">Porus</h1>

This is a toy chess engine in Rust, though reasonably well optimized for CPU move generation. I've occasionally used this to mess around with different RL strategies, but these remain unpublished

- Last profiled at <a href="https://github.com/StatusMentis/Porus/pull/6#issuecomment-1807202431">110 million nodes per second</a> in single-thread bulk peft, though seems to have degraded in recent toolchains to ~15 million
- With tentative improvements in 71f9e5b, iterative deepening ELO should top out at around 1750 against reference-calibrated Stockfish. However, I believe there is some sub-optimal move selection here
- Cargo targets: gui for manual inspection and play, cli for headless play, and perft for generation performance evaluation

Piece assets are provided by Uray M. János at greenchess.net. Work is therefore under [creative commons](https://creativecommons.org/licenses/by-sa/3.0/).

![Sample GUI Screenshot](docs/Sample_GUI_Screenshot.png)
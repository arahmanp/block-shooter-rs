# Block Shooter

Block Shooter is a small game that runs in your terminal. Move your ship, shoot the blocks that fall from above, and try to get a high score before a block reaches the bottom of the board.

The project is still in early development. This guide describes the game as it works today.

## Play the game

### Requirements

- A terminal that supports the usual keyboard input and text colors.
- A terminal window at least **43 columns wide and 24 rows tall**.
- Rust and Cargo, if you are building the game from its source code.

If the terminal is too small, the game shows a message asking you to resize it. You can resize the terminal while the game is open.

### Start

From the project directory, run:

```sh
cargo run
```

The game starts as soon as it opens.

### Controls

| Key | Action |
| --- | --- |
| `A` | Move left |
| `D` | Move right |
| `Q` | Quit |

The ship fires automatically, so there is no fire button. The game uses the lowercase `a`, `d`, and `q` keys.

### Rules and score

- Blocks appear at random positions along the top of the board and move down.
- Each block is five cells wide and two cells tall. A new block appears about every 2.5 seconds.
- Blocks have between one and five hit points. Their colors show their strength: green is weakest, then lime, yellow, orange, and red is strongest.
- Each bullet hit removes one hit point and adds one point to your score. A block disappears when its hit points reach zero.
- Your ship fires about twice per second. A bullet disappears when it hits a block or leaves the top of the board.
- The round ends when any block reaches the bottom of the board. Try to destroy blocks before they get there.

After the round ends, the game waits briefly before returning to the terminal.

## Build and run as a developer

This is a Rust 2024 project. To build it without starting the game, run:

```sh
cargo build
```

To check the source for compilation errors without producing a normal build, run:

```sh
cargo check
```

To run the project's tests, run:

```sh
cargo test
```

The game uses Cargo to manage its dependencies. The main dependencies are [Ratatui](https://ratatui.rs/) for drawing the terminal interface, [Crossterm](https://github.com/crossterm-rs/crossterm) for terminal input and setup, and `fastrand` for random block positions and strength.

## How the code is organized

- `src/main.rs` sets up the terminal, runs the game loop, and restores the terminal when the game exits.
- `src/game.rs` handles input, checks the terminal size, updates the game, and draws the score and controls.
- `src/board.rs` stores the player, bullets, and blocks. It creates objects, moves them, checks hits, and draws the board.
- `src/player.rs` controls the ship, automatic firing, and score.
- `src/bullet.rs` defines bullet movement and drawing.
- `src/block.rs` defines block strength, damage, movement, and color.
- `src/setting.rs` contains the board size, speeds, firing rate, block generation rate, and game-loop timing.
- `lab/player.py` is a small Python experiment that prints a ship shape. It is not used by the Rust game.

The game updates at 30 steps per second. To tune its size or pace, start with the constants in `src/setting.rs`. The board is 41 columns by 20 rows, inside a bordered play area that is 43 columns by 24 rows.

## Current scope

The game is a single-player survival round. It starts directly in the game and currently has no menu, pause, or restart feature. The score counts bullet hits, not only blocks destroyed.

## License

This project is available under the MIT License. See [`LICENSE`](LICENSE) for the full text.

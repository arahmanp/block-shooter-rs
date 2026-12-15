# Block Shooter

Block Shooter is a small game that runs in your terminal. Move your ship, shoot the falling blocks, and try to get a high score before a block reaches the bottom of the board.

<p align="center">
  <img src="assets/game_demo.png" alt="A cute cat" width="500" align="center">
</p>

**Version 0.1.0 is the first release.** It may still have bugs or unexpected errors. The Windows build and macOS use have not been tested properly on native systems. If you find a problem, please send feedback to the developer through the project's GitHub page. Include your operating system and what happened; an error message or steps to reproduce the problem are helpful.

## Install and run

The game needs a terminal window at least **43 columns wide and 24 rows tall**. If the window is too small, resize it before playing. Use the build for your operating system and processor type.

### Linux GNU x86-64

1. Open this project's **Releases** page on GitHub and download `block-shooter-v0.1.0-x86_64-linux-gnu.tar.gz`.
2. Extract the archive. For example, from the directory where you downloaded it, run:

   ```sh
   tar -xzf block-shooter-v0.1.0-x86_64-linux-gnu.tar.gz
   ```

3. Open a terminal in the directory that contains the extracted `block-shooter` executable. If extraction created a new folder, enter that folder first.
4. Start the game:

   ```sh
   ./block-shooter
   ```

   If the system says the file is not executable, run `chmod +x ./block-shooter` and try again.

If you want to start the game from any directory, you can place the executable in a directory that is included in your `PATH`. Then run `block-shooter` in your terminal. Make sure the executable permission is enabled.

### Windows x86-64

1. Open this project's **Releases** page on GitHub and download `block-shooter-v0.1.0-x86_64-windows.zip`.
2. In File Explorer, right-click the ZIP file and choose **Extract All**.
3. Open PowerShell or Windows Terminal in the folder that contains `block-shooter.exe`.
4. Start the game:

   ```powershell
   .\block-shooter.exe
   ```

You can also add the folder containing `block-shooter.exe` to your Windows `PATH` if you want to start it from any directory.

### macOS

There is no prebuilt macOS executable in this release. To play on a Mac, build the game from its source code:

1. Install Rust and Cargo if they are not already installed. See the [Rust installation guide](https://www.rust-lang.org/tools/install).
2. Download or clone this project's source code and open a terminal in the project directory.
3. Build the release executable:

   ```sh
   cargo build --release
   ```

4. Start the game:

   ```sh
   ./target/release/block-shooter
   ```

The first release has not been properly tested on a native macOS system, so you may see errors while building or running it. Please send the developer feedback if that happens.

## Playing

The game starts as soon as you run it. The ship fires automatically, so you do not need to press a fire button.

| Key | Action |
| --- | --- |
| `a` | Move left |
| `d` | Move right |
| `q` | Quit |

For game rules, scoring, and more playing tips, see [`HOW_TO_PLAY.md`](HOW_TO_PLAY.md).

## Build and run from source

This is a Rust 2024 project. With Rust and Cargo installed, run these commands from the project directory:

```sh
cargo run
```

To build a release executable without starting the game, run:

```sh
cargo build --release
```

To check the source for compilation errors, run `cargo check`. To run the project's tests, run `cargo test`.

The main dependencies are [Ratatui](https://ratatui.rs/) for drawing the terminal interface, [Crossterm](https://github.com/crossterm-rs/crossterm) for terminal input and setup, and `fastrand` for random block positions and strength. Cargo reads the dependencies from `Cargo.toml` and `Cargo.lock`.

## Project layout

- `src/main.rs` sets up the terminal and runs the game loop.
- `src/game.rs` handles input, terminal size, game updates, and the score and controls display.
- `src/board.rs` stores the player, bullets, and blocks, and manages their movement and collisions.
- `src/player.rs`, `src/bullet.rs`, and `src/block.rs` define the game objects and their behavior.
- `src/setting.rs` contains board size, speeds, firing rate, block generation rate, and game-loop timing.
- `lab/player.py` is a small Python drawing experiment. The Rust game does not use it.

The game updates 30 times per second. The board is 41 columns by 20 rows, inside a bordered play area that is 43 columns by 24 rows. To adjust the game size or pace, start with the constants in `src/setting.rs`.

## License

This project is available under the MIT License. See [`LICENSE`](LICENSE) for the full text.

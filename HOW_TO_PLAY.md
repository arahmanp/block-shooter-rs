# How to Play Block Shooter

Block Shooter is a terminal game about stopping falling blocks. Your goal is to destroy blocks and earn as many points as you can before any block reaches the bottom of the board.

## Before you start

Open the game in a terminal that is at least **43 columns wide and 24 rows tall**. The game checks the terminal size when it starts. If the window is too small, make it larger and the game will continue.

For installation steps for Linux, Windows, and macOS, see [`README.md`](README.md).

## Controls

| Key | Action |
| --- | --- |
| `a` | Move the ship left |
| `d` | Move the ship right |
| `q` | Quit the game |

The keys are lowercase. The ship moves one space each time you press `a` or `d`. It cannot move past the edge of the board.

## How the game works

- Your ship stays near the bottom of the board.
- The ship fires automatically about two times per second. You do not need to press a button to shoot.
- Blocks enter at random positions along the top and move down. A new block appears about every 2.5 seconds.
- Each block is five spaces wide and two spaces tall. Blocks take between one and five hits to destroy.
- A bullet removes one hit point from the block it hits. The block disappears when all its hit points are gone.
- If any block reaches the bottom of the board, the round ends. The game waits briefly and then returns you to the terminal.

## Block colors and strength

The block color shows how many hits it can take. Green blocks are the weakest; red blocks are the strongest.

| Color | Strength |
| --- | --- |
| Green | 1 hit |
| Lime | 2 hits |
| Yellow | 3 hits |
| Orange | 4 hits |
| Red | 5 hits |

The exact colors can look different depending on your terminal and its color settings.

## Score

You get **1 point for every bullet that hits a block**. You get a point even if the hit does not destroy the block. For example, a five-hit red block gives five points if you hit it five times before it reaches the bottom.

The score is shown above the board while you play. The game is a survival round: try to keep blocks from reaching the bottom and beat your previous score.

## Tips

- Watch where new blocks appear and move under them so your automatic shots can hit them.
- Start shooting at stronger blocks early; they need more hits to disappear.
- Keep moving when needed, but do not forget to watch blocks in other columns.

## Found a problem?

Version 0.1.0 is the first release and may have bugs or unexpected errors. Windows and macOS have not been tested properly on native systems. If you run into a problem, please send feedback to the developer through the project's GitHub page. Include your operating system, what you were doing, and any error message you saw. Steps to reproduce the problem are also helpful.

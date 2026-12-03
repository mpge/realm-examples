# Play Clearing locally

Use Rust 1.99 or newer and Cargo. Run all setup, server and client commands from the `clearing` directory of this checkout so the processes see the same environment and SQLite database.

## First run

```sh
cd clearing
cp .env.example .env
cargo run --bin server -- key:generate
cargo run --bin server -- migrate
cargo run --bin server -- player:create
```

Copy the environment file and generate the key on first setup. Keep that key for subsequent runs. The account command prompts for a **player name** and password. Run `player:create` again to give a second player a separate account.

## Join the meadow

Open three terminals in `clearing` and keep both servers running.

| Terminal | Command | Purpose |
| --- | --- | --- |
| 1 | `cargo run --bin server -- serve` | Serve HTTP login requests. |
| 2 | `cargo run --bin server -- game:serve` | Run the authoritative game and WebSocket listener. |
| 3 | `cargo run --bin client` | Enter a player name and password, then play in the native window. |

Launch a second client from another terminal and sign in as the other player to try barter. [Controls](../README.md#controls)

The client defaults to `http://127.0.0.1:8000/realm/token` for sign-in and `ws://127.0.0.1:7777` for the game. Override them with `--token-url` and `--game-url`, or with `CLEARING_TOKEN_URL` and `CLEARING_GAME_URL` in the client's environment. [Client arguments](../clearing/src/bin/client.rs)

## Reproduce the README image

From `clearing`, run `cargo run --bin client -- --screenshot ../docs/clearing.png` with a compatible wgpu adapter. The client draws the fixed planting layout and starter pack through the same paint function as the window, at 1000 by 700 pixels. [Screenshot implementation](../clearing/src/client/mod.rs)

## Command summary

Clearing is a small multiplayer meadow where players gather timber and ore, fight goblins, and barter. From `clearing/`, copy `.env.example` to `.env`, run `cargo run --bin server -- key:generate`, then `cargo run --bin server -- migrate` and `cargo run --bin server -- player:create` for each player. Run `cargo run --bin server -- serve` and `cargo run --bin server -- game:serve` in separate terminals using the same directory and environment, then launch `cargo run --bin client` and sign in. Use `cargo run --bin client -- --screenshot out.png` to render the starting meadow offline.

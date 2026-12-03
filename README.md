# Clearing

<h3 align="center">A playable Realm example about gathering, fighting and trading in a shared meadow.</h3>

<p align="center">
  <a href="docs/play.md"><b>Play locally</b></a> &nbsp;·&nbsp;
  <a href="#controls"><b>Controls</b></a> &nbsp;·&nbsp;
  <a href="clearing/src/game.rs"><b>Game source</b></a>
</p>

<p align="center">
  <img src="docs/clearing.png" alt="Clearing’s starting meadow, with ribbonwillows to the west, amber seams to the east and a player on the path." width="850">
</p>

## What is Clearing?

Players share a meadow of ribbonwillows, amber seams and wandering reedcap goblins. Click a resource and your character approaches it. The server checks the interaction and sends the pack counts and skill levels back to the native client.

<table>
<tr>
<td width="63%" valign="middle">

### Find a second harvest

Chop a ribbonwillow for one log and 15 Woodcutting XP. The tree regrows after four seconds of simulation time. Amber seams yield one ore and 18 Mining XP and recover after five seconds. [Meadow rules](clearing/src/game.rs)

</td>
<td width="37%" align="center">

<code>ribbonwillow → log + XP</code><br>
<code>amber seam → ore + XP</code>

</td>
</tr>
<tr>
<td width="37%" align="center">

<code>1 log ⇄ 1 ore</code><br>
<code>Y accept · N decline</code>

</td>
<td width="63%" valign="middle">

### Barter with a neighbour

Walk up to another player and offer one log for one ore, or the reverse. The recipient sees the exact terms. An outstanding offer expires after 20 seconds of simulation time or when the players move out of reach. [Barter implementation](clearing/src/trade.rs)

</td>
</tr>
<tr>
<td width="63%" valign="middle">

### Return to your character

A named account signs in through the HTTP token route before joining the game socket. Position, inventory and skill XP persist in SQLite. The multiplayer test follows two players through gathering, chat, barter and saving. [Two-player test](clearing/tests/multiplayer.rs)

</td>
<td width="37%" align="center">

<code>name + password → token</code><br>
<code>game socket → meadow</code>

</td>
</tr>
</table>

## Features

<table>
<tr>
<td width="33%" valign="top">

**Explore**

- Click to move
- Follow a target into reach

</td>
<td width="33%" valign="top">

**Gather**

- Chop ribbonwillows
- Mine amber seams

</td>
<td width="33%" valign="top">

**Fight**

- Attack wandering reedcaps
- Defeated goblins respawn

</td>
</tr>
<tr>
<td width="33%" valign="top">

**Play together**

- Send chat with Enter
- Accept, decline or cancel a barter

</td>
<td width="33%" valign="top">

**Progress**

- Pack counts and skill levels on the HUD
- Saved position, inventory and XP

</td>
<td width="33%" valign="top">

**Run and inspect**

- Headless gameplay tests
- Offline PNG from the client draw path

</td>
</tr>
</table>

## Built with

<img src="https://img.shields.io/badge/Rust-294B46?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust">

Clearing uses Realm’s public server, testing and native client APIs. The meadow, actors and HUD are drawn in Rust.

## Quick start

With Rust 1.99 or newer, Cargo and a compatible graphics adapter, render the starting meadow from this checkout. The screenshot path runs without a server or player account.

```sh
cd clearing
cargo run --bin client -- --screenshot out.png
```

Open `out.png`, or [start the multiplayer game](docs/play.md) to explore with a second player.

## Controls

| While playing | Input |
| --- | --- |
| Walk or interact | Left-click open ground, a willow, a seam or a goblin. |
| Choose a trading partner | Click another player and wait until you are in reach. |
| Offer goods | Press **L** to give a log for ore or **O** to give ore for a log. |
| Reply to an offer | The recipient presses **Y** to accept. Either player can use **N** to close it. |
| Chat | Press **Enter** to compose and **Enter** again to send. **Esc** cancels. |

## Learn more

| Topic | Reference |
| --- | --- |
| Run the game | [Accounts, terminals and screenshot](docs/play.md) · [Local configuration](clearing/.env.example) |
| Read the game | [Starting map](clearing/src/meadow_map.rs) · [Drawing code](clearing/src/client/art.rs) · [Headless tests](clearing/src/game/tests.rs) |

## License

[MIT License](LICENSE), copyright © 2026 Matthew Gros.

Realm is an independent project and is not affiliated with or endorsed by Laravel Holdings Inc.

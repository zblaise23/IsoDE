# IsoDE (working title)

An isometric, turn-based conspiracy RPG prototype: Fallout 1/2 structure, Deus Ex paranoia, GURPS-style dice.

```
cargo run      # play
cargo test     # rules, pathing, and a headless combat soak test
```

## What's in the slice

- **Exploration:** click to walk (A* pathing), click people to talk, click the terminal to use it.
- **Detection:** Halcyon guards see 8 tiles with real line of sight. Walls and closed doors block it.
- **Turn-based combat:** initiative comes from GURPS Basic Speed, and AP = Basic Move + 3. A shot is 3d6 roll-under Guns with the GURPS range table, then the target rolls Dodge, then damage minus DR. Breaking line of sight for two rounds ends combat.
- **Dialogue:** static trees with flags and skill-gated options (Fast-Talk).
- **Consequences:** getting Vasquez's code gives +4 to Computer Operation. Failing the hack trips an alarm that brings every guard.

## Layout

| file | what |
|---|---|
| `src/rules.rs` | dice, success rolls and crits, stats and derived stats, weapons |
| `src/map.rs` | ASCII map parsing, A*, Bresenham line of sight |
| `src/game.rs` | game state, input, exploration, combat, AI, the test map |
| `src/dialogue.rs` | dialogue trees and terminal text |
| `src/render.rs` | isometric drawing, lighting, HUD, overlays |
| `src/iso.rs` | isometric camera and projection |

Note: `fontdue` is pinned to 0.9.3 in `Cargo.lock` because 0.9.5 needs rustc 1.87+.

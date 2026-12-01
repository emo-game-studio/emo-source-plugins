# Host integration

Run one engine per match server. Call the Rust library via `Engine::handle(&event)` serially, or exchange one JSON object per line with `emo-source run`. Action execution belongs to the host. A plugin may return several actions, in registry order. The host should complete applicable actions before taking the next snapshot. An action's `player` and `life` refer to a connection ID and its spawn generation. Recheck both for delayed application. Map-wide actions omit the player.

## Embedded ABI v1

Load the musl shared library in the ARM64 host. Call `emo_rules_v1_open(config_json)` with a NUL-terminated UTF-8 JSON configuration. Check the returned opaque pointer before use. Call `emo_rules_v1_event(handle, event_json)` serially and copy the returned NUL-terminated JSON before the next call. It follows the CLI sequence, actions and error contract for typed events. Call `emo_rules_v1_close(handle)` once. Handles own distinct match state. The embedded API uses memory-only profiles, including session-only loadouts when configured.

## Event contract

| Field | Meaning |
| --- | --- |
| Seq, Time | Strictly increasing event sequence for the engine instance, and monotonic game seconds. Time may restart at map change. |
| Kind, Map, Round | Begin with `map_start` and a map name. Send `round_start` with a strictly increasing round ID within the map. Supply the current round on gameplay events. |
| Players | Complete current roster on each event. IDs are connection IDs. Include a disconnecting player in its final `disconnect` event, then remove it. Increment Life for every spawn, even a live respawn. |
| Actor, Other | Subject and optional secondary player. Death and damage use victim then attacker. Commands use caller then optional target. Both IDs must appear in Players. |
| Command, Text | Normalized command without a chat prefix, and command argument. A trusted host intercepts private chat before broadcast or logging and delivers `owner_reply` privately. Only the host sets Owner and Admin. |
| Position, Seconds | For `bomb_planted`, world XYZ and remaining fuse seconds. Report the authoritative end using `round_end`, `bomb_defused` or `bomb_exploded`. |
| Day | Optional host calendar day for the daily bot-rating limit, with UTC date as the default. |
| Spawns, Capacity | Map-specific candidate spawns at `map_start`, and server slot capacity for AFK decisions. |

Call `tick` regularly for timers. Use `input` for actual player activity, not every idle user command. Feed `roster_changed` after membership changes. Send `choose_spawn`, `before_damage`, `before_collision` and `buy` before committing the corresponding host operation. The `takeover` action requires an atomic transfer of the observed teammate Bot's equipment and position and retirement of that Bot in the same round. Trusted `movement_sample` observations feed moderator review. `bot_sight` carries the observed enemy as Other and its visibility; `nav_step` can report a blocked route or invalid target. The field and action definitions live in [model](src/model.rs) and [engine](src/lib.rs).

## Loadout presets

With `emo-loadouts` enabled, `NoEconomy` emits `economy_rules` at map start with `cash: 0`, `purchases: false` and `awards: false`. A host with a wallet or payout path must enforce the policy before crediting or debiting balances. It can also dispatch `before_cash_award` and honor `deny_cash_award`. When purchases are disabled, silently consume buy-menu, equipment, direct buy, rebuy, autobuy and ammunition commands before input throttling. Preserve any open loadout or vote menu. The ARM64 prototype has no cash ledger or retail shop and sends zero local cash and an inactive buy zone on the wire.

With `SpawnSuppressed`, an `equip` action contains `suppressed_weapons`, a list of compatible weapon names in the grant. Initialize attachments and select the matching world model and first-person draw before sending the first snapshot for that spawn. In CS:S build 11003710 the regular M4A1 and USP classes each expose `m_bSilencerOn`. Set the switch timer to zero and deploy the silenced draw immediately. The optional suppressor toggle for already held weapons is a separate action.

## Bot socket adapter

`watch-bots` polls the Linux abstract Unix datagram socket `css-arm64-bot-events` every 100 ms. Its write operation is `respawn` with expected life and round. It processes a single authoritative `de_dust2` world. A full host that already applies deathmatch respawns should use one respawn owner. Socket polling can coalesce intermediate changes between snapshots. The adapter does not forward weapon, economy, chat or HUD actions into the stock game protocol.

## Verification

```sh
cargo test --locked
cargo build --release --locked
python3 tests/replay.py target/release/emo-source
```

The tests exercise each catalog entry, replayed sequence numbers, stale lives and rounds, access to private commands, optional defaults, persisted preferences and the daily rating cap. The live socket check requires a separate running test host with four mixed-team Bots and the compiled binary available to it. Run `python3 scripts/check_bot_host.py /path/to/emo-source` from the host's application directory. It changes the test round, plants a C4 through the event API, kills one CT, verifies the plugin's respawn acknowledgment and measures subsequent horizontal movement.

Existing JSONL hosts can replace the executable at the same path. Go hosts embedding the previous library can pin revision `79ede16` during migration, then switch to the JSONL interface. Profiles use the same field names and are saved through a mode-0600 temporary file and atomic rename.

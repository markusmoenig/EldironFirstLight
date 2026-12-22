# First Light gameplay and authoring plan

This is the scope of the work. See the guide and the implementation checklist for what currently runs. Keep the two makers independently releasable. Preserve Ultimate RPG Creator's interface, behavior, project files and private host. Keep its party, boats, two moons and separate battlefields optional for a first-person game.

## Delivery

Publish First Light as one Rust package. Develop portable gameplay in modules of the existing rpg-rules library. Keep RPGCore as the source of truth. Import its tested sources into First Light before cutting a release, including the visual and color modules. No registry release of a helper crate is required. Retain separate game hosts, artwork and editors. License our code under MIT OR Apache-2.0. Preserve asset credits and licenses independently.

## Scenarios and acceptance criteria

1. **Properties and change events.** Allow several independent watchers per behavior. Watch player or subject health, percentages, mana, experience, attributes, conditions, inventory, equipment, flags, variables and the clock. Support comparisons, edges, assignment, addition, subtraction, value substitution, chained changes and cycle protection. A low health warning fires only when crossing the boundary. Keep a searchable flag catalog with descriptions, references and safe renames. Decide whether each value belongs to the character, party, placement or shared world before replication.
2. **Actors and routines.** Give a character a separate routine graph. A guard walks around obstacles to a named area at dusk, wanders inside its bounds with pauses and returns home at dawn. Support alignment, reaction, independent placement state, skills, attribute progression, conditions, groups and configurable gold and loot. Filter actor entries by map. Keep First Light's reusable definitions and allow deliberate copies. Recruits use individual health, mana, equipment, known spells and orders while sharing the player’s pack.
3. **Environment.** A tile trigger survives repainting. A terrain effect follows ground. A fixture can have its own graph as well. Run tile, object and terrain handlers in order, stopping on travel. Author movable markers, named destinations on storeys, doors, key locks, chests, traps, seats, beds, levers, pressure plates, secret walls and books.
4. **Graph workflow.** Preserve one list and one graph per event. Provide context-sensitive nodes, help, drag placement, Run and forced Yes/No paths without gameplay side effects. Keep branch validation and undo. Allow live testing and deliberate edits during play.
5. **Items and production.** Model equipment, weapon reach, persistent state, named appearances and playback, burning fuel and light radius, extinguishing, dropping and recovering a light, crafting, crops and renewable resources. One item must never spend another instance's fuel.
6. **Combat and magic.** Build first-person targeting, line of sight, areas, status durations, fields, movement, summons, healing and revival on the payment checks. Make effects reusable in new spells. Include recipes, favorites, feedback and custom icons. Keep a test for failed targeting that spends nothing.
7. **Story and services.** Custom dialogue replies, quest objectives and completion history, shop stock, separate healer fees, cast selection, named sounds, adjustable earthquakes and timed, scoped Color FX driven by properties. Keep staged transactions atomic when the player cancels.
8. **Persistence and shared play.** Local checkpoints must restore the live map, clock, actor positions, belongings and story state without changing authored content. An authoritative host resolves targets and costs, separates private rewards from public fixtures, orders commands, rejects stale input and prevents duplicate claims after reconnect or restart. Prove this with two players. Keep public deployment, account provisioning and managed hosting separate from local development.

For First Light, a step means crossing a cell. Use map, storey, position and stable placement identity together. Camera frames must never tick gameplay. NPC schedules and world timers belong to the simulation clock. Network clients should receive only their own private state plus relevant public changes.

## Implementation checklist

| Area | In First Light | How to verify |
| --- | --- | --- |
| Events and properties | One list and canvas per trigger, multiple independent change events, comparisons, flags, variables, skills and named settings | Follow the [health warning](../docs/how-to/behavior.md#warn-the-player-once-on-low-health). |
| Actors | Placement variants, group rewards, loot, stats, alignment, reactions, named patrol areas, pauses, routines and pathfinding on a storey | Assign a time range to a guard and put a wall between the guard and its destination. |
| Map layers | Tile markers, object and ground bindings, named locations and fixtures | Repaint the ground and check that the independent marker remains. |
| Graph | Scrollable Conditions and Actions, diamond checks, labeled ports, draft previews, arrangement, single-event copy and paste, undo and temporary Play edits | Trace both paths in the vault example. Stop after editing a line during Play. |
| Items | On Use graphs with built-in actions and cancellation, equipment, artwork states, fuel per lamp, dropping and recovering items, stations, recipes, seed plots and resources | Run the [crafting exercise](../docs/how-to/libraries.md#grow-and-craft). |
| Spells | Editable On Cast graphs, shared presets, explicit aiming, caster and aid selection, private icons, costs, favorites, fields, status effects, movement, summoning and area spells | Try a fire bolt without a target, then with a target. Observe the mana balance. |
| Story | Custom replies, quests and journal objectives, travelling companions, shop, healing, teaching, named sounds, camera shake and layered Color FX with spatial targets | Talk to the innkeeper, cancel, then repeat the purchase. |
| Persistence | Desktop checkpoints and a [local development host](../DEVELOPMENT.md#play-and-the-development-room) with ordered requests, private characters and shared world state | The room tests simulate a failed save, two clients reaching one chest, out-of-order commands and a restart. |

Crops use elapsed days or movement steps. Most spell and visual durations use steps. Clock watches sample the game minute. Camera shake uses seconds. The Journal controls Follow, Guard, Hold and Assist. Full party formations, ship travel, two moon calendars, separate battlefields, a native multiplayer client and public hosting are outside this first-person implementation. The room shares the editor’s simulation code and uses two local endpoints for testing. An independently deployed service still needs account identity, controlled access, a persistent server clock and interest management at world scale.

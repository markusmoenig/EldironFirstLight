# Shared RPG systems for Ultimate RPG Creator and Eldiron First Light

**Product direction.** Both makers should eventually let creators build and run persistent multiplayer RPGs. Ultimate RPG Creator (URPG) is a commercial product with its own audience and roadmap. Its creators should be able to publish a shared top-down adventure without moving to First Light. Both products should retain immediate, offline solo Play.

**Recommendation.** Share the parts that should produce the same answer in both games. Give each maker its own world, controls, presentation and rules for space and time. Use URPG's existing multiplayer prototype to test the shared rules. Keep both applications independently buildable and releasable.

**Status.** Both products now use [RPGCore](https://github.com/markusmoenig/RPGCore) for artwork colors and grading. First Light uses the shared visual timing library for map styles, entry transitions and daylight. First Light bundles a synchronized source snapshot of the gameplay rules. URPG pins its tested Git revision independently. The design below records the original review and the remaining work. The review covers the local URPG 0.6.7 working tree, including changes beyond commit `cba0444`. Paths prefixed with URPG refer to the sibling checkout.

## Working implementation

The `rpg-rules` crate shares graph traversal, branch numbers, progression, bounded healing, stack changes and reagent payments. URPG retains existing script nodes and the saved character format. First Light’s [encounter adapter](../src/editor/encounter.rs) supplies starter actors, a reusable brass key, a healing spell, two reward chests, a lock and a conversation. The inspector edits the existing events. The player chooses targets in first person. Stopping Play resets the simulation.

URPG keeps its existing solo and private online features. Its project format, editor, network protocol and hosted world state stay in URPG. A change to the shared rules should preserve the existing tests and the rendered behavior inspector and graph views in both desktop menu modes.

First Light uses placement IDs and tests two players against one serialized fixture state. The private URPG host currently uses map and coordinate within a fixed revision. First Light now has a two-seat loopback development room. Native Play remains local. [Actors, items and spells](../docs/how-to/libraries.md) are editable. First Light’s [event reference](../docs/how-to/behavior.md) lists the supported actions. The local host adapts URPG’s turn to a tile crossing. First Light has no two-moon calendar, ship navigation or party recruitment, so the two moon tests, Board Ship and Offer to Join remain specific to URPG. Dialogue choices use yes/no branches. Color FX uses four view tints. Sound uses three synthesized cues. NPC movement currently follows clear paths on the current storey.

The rules engine stages a path before changing player or fixture state. Questions and stock selections replay the path with its original time and random seed. Each purchase must still be offered and affordable. Award milestones are private to a player. Creature HP, reactions, visibility and fixture claims belong to the world. The editor restores its authored map snapshot on Stop. A live host still needs command authorization, position synchronization, durable transactions and world migrations.

## One encounter in two makers

A creator places a locked crypt door, gives a warden a line of dialogue and puts a brass key in a chest. A curse drains color as the player's health falls.

In URPG the player approaches by grid steps and chooses a direction. In First Light the player looks at the latch and reaches for it. Each game decides which door is within reach. The same rule can check who has the key, change the door's state and decide who hears the reply. Each renderer depicts the result in its own way.

In shared Play, both players see the open door. Only the wounded player sees the world lose color. A shared chest awards one key even when two players reach it together. This encounter tests the boundaries better than a complete port of either editor.

## What the source supports

| Area | Strong candidates for shared Rust code | Work that stays with the maker |
| --- | --- | --- |
| Palette | Swatches, validation, OKLab matching, remapping, palette file parsing | Brush lookup, atlas layout, network access and picker UI |
| Map visuals | Optional style ID, entry settings, timestamped transitions, clock and daylight curve | Style assets, map links, time progression policy, sky, GPU capture and compositing |
| Output palette | OKLab mapping, blend strength, ordered dithering and matching Rust and WGSL implementations | Choosing the scene layers, pixel coordinates and GPU bindings |
| Color FX | Named grades, parameter ranges, effect IDs, cue data, fade math, grading equations | Resolving targets, attaching effects to draws, lighting and final output |
| Behaviors | Graph operations, branch traversal, validation, property tests, change detection and selected action rules | Supported events, interaction targeting, action scheduling, editor widgets |
| Items and actors | Item identity and state, inventory changes, stat calculations, rewards, fixture rules | Art references, poses, party control, movement, time units and encounter flow |
| Multiplayer | Connection handling, revision checks, command sequencing, ownership and persistence patterns | Movement model, prediction, relevant world data and game-specific packet contents |

Most modules are internal to one URPG crate. Its `tileset-generation` feature already exposes selected palette functions in `src/lib.rs`. That offers a useful comparison point during extraction. Depending on the whole application would also bring its unrelated systems and build requirements.

### Sharing and releasing code

RPGCore contains `rpg-color`, `rpg-visual` and `rpg-rules`. Ultimate RPG Creator pins the tested [shared backend revision](https://github.com/markusmoenig/RPGCore/commit/64993223fb1fde686ae259aadfe8d2ea75341124). First Light imports the three modules into one package. See [the synchronization workflow](../DEVELOPMENT.md) and [gameplay coverage](gameplay.md).

For the first extraction, URPG passed the same 278 release tests before and after. Each built-in palette produced identical RGBA bytes across the 1728 × 600 tilesheet. The assembled shader, grade rows and sample serialized FX library matched. First Light's five fixed Crypt renders matched at default settings.

For gameplay, first make one URPG action work the same way in solo and online Play. Then try that action in First Light. Extract the proven rule and its tests together. A rule that needs to know which tile is north, how long a turn lasts or which button was pressed still contains a product decision. Leave that part with its maker.

## Editable styles

### Preserve what the artist painted

The shared library stores a palette's name, author and RGB swatches, matches in OKLab, caches repeated source colors and preserves alpha. URPG's `src/palette.rs` owns the dialog, search and Lospec requests. First Light’s [Lospec picker](../src/editor/lospec.rs) accepts names, partial searches and palette links from Artwork or Output. Selected palettes travel with the project so Play works offline.

URPG's `src/tile_art.rs` composes pasted art over the originals, then remaps it. A brush's explicit replacements match the **source** RGB and override the automatic result. Two colors that map to the same swatch can still be edited independently. Keep the related-brush preview, copy and merge, Cancel, and single undoable Apply from `src/color_fx_editor.rs` and `src/editor.rs`.

The key difference is frame addressing. URPG's `BrushRef` includes stamp offsets and still-frame selection on a 24-pixel grid. First Light's [art pack](../src/editor/art.rs) mixes original cells, larger strips and actor poses. Let each catalog supply frame rectangles. Never equate brush numbers across products.

First Light keeps [composed source pixels](../src/editor/mod.rs) for Copy and Paste. Its [Style inspector](../src/editor/ui/style_panel.rs) previews a separate [display atlas](../src/editor/colors.rs), including pasted frames. Recoloring a brush matches original RGB across every frame. Apply saves the draft in one undo step. Cancel discards it. The shader reads flame masks and material cues from the source.

### Keep color grades distinct from rendering styles

The shared library supplies eight built-in grades, 15 controls, four tint colors, stable numeric references and project-owned duplicates. First Light displays the neutral grade as **Neutral**. URPG calls it **Classic**. First Light reserves **Classic** for the 16-color scene style.

URPG's `src/gpu.rs` caches grade programs. The shared WGSL evaluates up to 16 linked grade rows, each containing eight four-component values. URPG supplies a texture. First Light supplies one uniform row for the project grade and applies it to artwork before scene lighting. Plan, map thumbnails, brush previews, 3D and Play share this grade. The project stores its default style and each map can override it. Keys 1–5 offer temporary previews outside the inspector.

URPG's `src/play/color_fx.rs` resolves the project grade, then World, Map, Location, Tile and Self, with property-driven feedback last. It handles fades, durations, clearing and live or captured values. Preserve that order for artwork effects before lighting. A tile effect stays in place. A Self effect follows its actor. First Light must identify the receiving surface or entity when building the scene, including generated walls and moving actors.

### Editable styles in First Light

A [style asset](../src/editor/styles.rs) owns its artwork palette, brush recolors, effect library, active grade, output palette and dither controls. It remembers rendering and atmosphere overrides separately for each technique. The five built-in IDs remain reserved. An edit to a factory preset creates a project copy with a stable ID. Names can change independently of references. Projects from the original Colors inspector open with their colors in a First Light copy. Projects without saved colors start on First Light.

| Technique | Rendering and atmosphere controls |
| --- | --- |
| First Light | Ambient strength and tint, grain, mortar, floor light, reflections, falloff, glow, fog color and reach, vignette |
| Classic | Sixteen editable inks grouped by material, pixel size, dither, contrast, shade count, outlines, depth fade |
| Gothic | Stone, fire and silver fog colors, darkness, grain, reflections, floor lighting, fog and edge darkening |
| Storybook | Nine paint colors, band placement, softness, outlines, sunlight and mist |
| Woodcut | Ink and paper, stroke spacing, rotation, threshold, crosshatching, outlines and depth fade |

All five expose lamp power and contact shadows. The [inspector](../src/editor/ui/style_panel.rs) keeps the camera in place during edits. **Compare** shows the pre-edit look while held. Applying changes commits the entire library and selected ID in one undo step. Changes under **Artwork** and **Color FX** stay with the named style when techniques change. Plan uses the artwork and grade. Play and 3D also use the chosen technique and atmosphere.

The current order is **source art → artwork palette and recolors → grade → scene lighting and technique → optional output palette and dithering → entry transition → interface**. Original pixels determine flame emission and material classification. The [scene shader](../src/editor/scene.wgsl) uses the graded pixels for visible artwork. [Classic and Woodcut](../src/editor/styles.wgsl) already constrain the scene to their own inks.

### Sharing the output stage

RPGCore’s [output module](https://github.com/markusmoenig/RPGCore/tree/4895aae37eebfffe25863d8a00c00fa28e43c82a/crates/rpg-color/src) accepts up to 256 colors. It precomputes OKLab swatches. The software mapper and WGSL shader choose the nearest ink, then optionally distribute a second ink using an ordered Bayer pattern of size 2, 4 or 8. Amount controls the contribution of that second ink. Strength blends between the original and mapped pixel. Full strength keeps every scene color within the palette, including outlines, highlights and fog.

First Light applies this to the shaded 3D scene and its background. Plan, selection markers, HUD and editor controls stay outside the pass. A later URPG integration can reuse the mapper on composited world pixels before its HUD. URPG’s posterize grade continues to control levels per channel separately. Scoped grade stacks remain future work.

### World time and map entry

[**rpg-visual**](https://github.com/markusmoenig/RPGCore/tree/d8aaed8af9039a85c55fcce0c663e8ada82167e8/crates/rpg-visual) holds serializable appearance settings, style IDs, a generic transition timeline and a world clock. Sampling uses an explicit simulation timestamp. Sampling twice at the same time yields the same result regardless of frame rate. The clock can pause or wrap at midnight. URPG can retain turn-based advances and use the daylight curve with its own game minute. First Light advances continuously in local Play.

[First Light travel](../src/editor/travel.rs) resolves a gate to a stable destination ID, restores local doors and starts its entry timeline. Rendering uses a snapshot of the departing view and live destination pixels. A fade or blend is visual feedback. The simulation changes maps once, independently of animation length.

**Proposed online contract.** The server owns the world clock anchor, rate, map membership, gate checks and arrival. A successful transfer gives the travelling client source and destination IDs, the effective tick and transition settings for the published revision. Other players see the departure or arrival in their own map. Each client samples the timeline against synchronized world time. Late events start at their current progress. A reconnect without a source image can show the destination immediately. Never replay movement, unlocks or rewards to reconstruct a fade. Shared weather and private player effects need explicit scopes and separate events. The local room exercises gameplay authority. Synchronized transition playback remains a client task.

## Behavior and RPG rules

### Share the graph and the meaning of a step

In both makers, an event has its own step list and graph. In First Light, a behavior owns one graph per trigger. Each stores its own nodes, wires and positions. The [sidebar](../src/editor/ui/rules.rs) and [graph canvas](../src/editor/ui/graph.rs) edit the same data. Trigger and node ID together identify a step. Copying a behavior for a placement copies every event while preserving the placement ID. Both makers use RPGCore’s node IDs, wires, port types, connection editing and traversal. First Light validates both branches before committing a draft. URPG retains its compiler and direct jumps.

- **Structure.** URPG's `src/behavior.rs` has stable node IDs, wires, Next/Yes/No outputs and a cycle guard in `ScriptGraph::run_path`. The caller supplies the meaning of each node. `src/game/program.rs` validates branches, strips unreachable instructions and keeps IDs when compiling direct jumps. Keep IDs stable because checkpoints can refer to previously awarded milestones.
- **Properties.** `src/property.rs` already distinguishes a check, a transition and a proportional effect strength. Its bindings can read a live value or an event's previous value, current value or amount of change. `src/play/properties.rs` establishes baselines after loading and prevents a rule firing repeatedly in the same change batch. Preserve these details so reconnecting does not grant a reward or replay a damage flash.
- **Execution.** In `src/play.rs`, `Simulation::run_event` stages changes. Later checks can see earlier steps and a failed path can withhold transfers. Preserve that behavior when extracting shared operations. A dialogue that waits for an answer must recheck shared resources before committing the result.
- **Boundaries.** Today's `GraphNode` also carries sound patches, healer fees, ship direction and other URPG data. `Entry` knows about map layers, fixtures and farming. Keep those extensions local. Share a small vocabulary first, including On Interact, On Talk, Property, Show Dialogue, Give Item and Open Door. Each product and play mode should advertise which steps it supports and explain unsupported ones before publishing.

### Inventory and actors

URPG's `src/items.rs` separates item IDs, stacks, state and appearances. `src/fixtures.rs` and `src/play/fixture_runtime.rs` already handle key requirements and opening a chest once in solo Play. Extract eligibility and transfer rules. Keep art selection local. A First Light chest may animate through several poses while URPG switches to an open tile.

URPG's `src/combat.rs` separates authored character setup from live stats. Its physical damage function takes an explicit roll, which makes it a good candidate for testing identical outcomes in both makers. Reuse the formula only if both designs choose it. URPG's torch fuel, status durations and routines use turns. First Light still needs a timing decision. Share the consequences of expiry and let each game define when time advances.

Keep URPG's formations, battlefield transitions, ship movement, moon schedules and grid targeting available to its creators. First Light should handle its own collision, line of sight, reach and first-person animation. One game's combat schedule must never pause another player's independent session by accident.

## Multiplayer belongs to both products

### What is already running in URPG

URPG has **two execution paths**. Solo `PlayServer` owns a world snapshot and a `Simulation` with one active party, inventory, flags, quests and dialogue. The private online server has a `Room`, connected players and a `HostedWorld`. Both use graph traversal, some map and door rules and the shared property reader. Online Play runs a smaller set of operations.

| Current evidence in URPG | Consequence |
| --- | --- |
| `src/play/online_protocol.rs` and `src/play/online/transport.rs` use versioned JSON over WebSockets, a revision check, sequenced inputs and acknowledgements. The private test caps connections at 16. | Reuse session mechanics. The current snapshots contain grid positions, brush references, gold, doors and a test pouch. First Light needs continuous movement and its own state updates. |
| `src/play/online.rs` and `src/play/online/state.rs` implement rejoining, map chat, cooldowns, persistent doors, character position and gold. One player wins the bundled Harbor pouch. | Use the existing tests as a baseline. The pouch is special-case test content. General authored chest transfers remain future work. |
| `src/play/online_world.rs` runs door and gate graphs. It checks gold, time, moons and weather. Travel skips Color FX steps. A door with an unsupported action rejects the path. | A graph that works in solo Play can behave differently online. Reuse the same action implementation wherever a mode claims support. Turn visual steps into client cues with explicit recipients. |

Private playtests demonstrate useful mechanics. General online inventory, quest and combat support, public accounts, deployable server packages, managed hosting and scale remain separate work. See URPG's `docs/how-to/multiplayer.md` and `CONCEPT.md` sections 9 and 10.

### Shared direction

Run the same supported gameplay rules locally and on the authoritative host. Each maker validates movement and targeting in its own world. The host decides outcomes, updates persistent state and sends relevant facts or cues to clients. Rendering, input and audio stay on the client. A headless host should need rules and semantic definitions without loading either editor or a graphics device.

| Question | Proposed ownership |
| --- | --- |
| Which chest is this? | Stable world, map and placement IDs, separate from the brush, behavior definition and grid coordinate |
| Has it been opened? | Shared fixture state by default, with an explicit per-character option for personal quest rewards |
| Who has the key? | Character or party inventory according to the game rules |
| Who experiences a curse? | The rule chooses an audience separately from the visual target. A player may see their entire world desaturate while the other player sees normal colors. |
| What survives a reconnect? | Authoritative inventory, fixture state, quest progress and ongoing conditions. Rebuild persistent visuals from state. Do not repeat a one-shot flash. |

Keep local live editing immediate. Treat a published world as a known revision. URPG currently checks the supplied project bytes for network compatibility. Plan explicit upgrades for saved worlds and keep old saves readable. Changing a style should never reset a chest. Separate the question of which clients can join from the question of whether persistent state needs migration.

### Commercial independence and delivery

URPG should benefit directly from every shared gameplay improvement. Preserve its existing projects, solo checkpoints, packaged games and private playtests. Protect both products' release schedules through independent version pins and compatibility tests. Avoid a permanent sibling-folder dependency. RPGCore is public. The shared code uses MIT OR Apache-2.0. Hosting terms for multiplayer remain open. Keep each product's paid content, licensing and publishing workflow separate.

## Proposed order of work

1. **Prove the palette boundary.** Run the same matching and recolor examples in both catalogs. Verify transparent pixels, pasted frames, a multi-cell URPG stamp and every First Light torch frame. Copy still returns source art. Cancel and Undo restore the prior result.
2. **Maintain editable styles.** All five techniques are editable. Keep the GPU tests for every slider, the two-ink Woodcut result with a grade, original artwork, style comparison and project round-tripping.
3. **Close one URPG online gap.** Use an authored chest with a Give Item action in solo and private online Play. Two players attempt the same chest. A failed requirement consumes nothing. A successful claim persists the item and the empty chest together. Retries, reconnects and a server restart never duplicate it.
4. **Repeat the encounter in First Light.** Give two independently placed chests the same art and behavior. Confirm independent state, a shared door, private low-health feedback and identical supported rule outcomes. Exercise continuous movement separately from URPG grid movement.
5. **Expand from evidence.** Add further shared operations when both games need them. Decide combat timing, party ownership, save upgrades and hosting separately. Avoid a wholesale rewrite of the commercial editor.

The overall design succeeds when a creator can change the look of the Crypt freely and a URPG creator gains a real multiplayer interaction, while each maker still feels built for its own kind of adventure.

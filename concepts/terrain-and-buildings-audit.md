# Terrain, houses and structures in First Light

**Follow-up.** The first implementation covers the six cases below and the [Structures and Level pad workflows](../docs/how-to/floors.md#houses). See the [regression tests](../src/editor/tests/construction_tools.rs). The findings and reproduction steps describe the state before those changes.

**Design review of the 0.3.3 working tree.** Keep the terrain and storey model. Fix destructive edits and inconsistent height checks first. Then try two dedicated tools in Plan and Plan + 3D, **Level pad** and **House**. These are proposals.

The starter proves that a carefully prepared site works. The harder test is changing the site after the inn has a neighbour, a return door and a quest attached to it.

## What already works

- **Sculpting.** Shared corners, two triangles per tile and one undo per stroke are good foundations. [Brushes](../src/editor/landscape.rs) read the original terrain, so passing over a spot twice in one drag doesn't double the rise. [Walking](../src/terrain.rs) samples the same diagonal as the mesh. Keep exact corner entry for repairs.
- **Walkable structures.** The [Tavern](../docs/how-to/floors.md) has a real gallery and basement. The [bridge](../docs/how-to/authoring.md#bridge) has usable space below the deck. Keep cells, spans, boundaries and storeys as the source of collision and movement. Keep automatic rails and individual edge overrides.
- **Multi-tile edits.** [Arches and lintels](../src/editor/opening.rs) already demonstrate a useful pattern. Validate the whole cut, select through any part, keep the door and its link on one anchor, and restore displaced walls when narrowing.

## What breaks when editing

Each case below was reproduced in a temporary Rust test. The proposed checks describe the desired result.

| Priority | Reproduction and observed result | Change and regression check |
| --- | --- | --- |
| First | Put an On Enter tile event on Floor +1, one tile ahead of a proposed Ground stair. [Stairs](../src/editor/building.rs#L102) remove the upper cell and its event. [Opening](../src/editor/building.rs#L672) also removes it directly. Both results reload successfully. | Inspect both floors before a cut. Identify the event and its coordinates. Block the whole flight until the conflict is resolved. A rejected operation must leave the project unchanged. |
| First | Paint Timber Frame over Overland's linked inn door at (6, 2). [Place](../src/editor/mod.rs#L1264) removes the door and link. [Edges → Wall](../src/editor/building.rs#L647) skips it. Undo restores the link. | Give both wall tools the same occupied-cell policy. Reserve destructive replacement for a deliberate action. Show skipped cells before release. |
| First | On an outdoor map with only Ground, level the site at +3. Paint a closed ceiling of height 2.50. Its [absolute cap](../src/editor/building.rs#L67) is 2.50, below the floor. The blocked tile survives reload. Even adding an empty storey now fails because [clearance](../src/editor/building.rs#L90) starts checking the map. | Give flat outdoor ceilings a physical base at the site elevation. Define a level reference for a sloping site or reject it with a leveling hint. Validate clearance on a single storey too. Expect a cap of 5.50 on this pad before any upper slab. |
| First | Widen a freestanding outdoor arch at (0, 0) east to two tiles. Set corner (2, 0) to +1. [Sculpting](../src/editor/landscape.rs#L303) allows it. After reload the side is impassable and the anchor remains passable. | Protect the entire threshold during sculpting, including unlinked frames and wings. Recheck level support and headroom after adjacent edits. |
| Next | On a 5 × 5 outdoor patch at +3, use Smooth at radius 1, full strength on a corner tile. The outer corner drops to 1.3125 and the tile becomes too steep. The [average](../src/terrain.rs#L52) includes zero elevations beyond the map. | Average only corners belonging to existing terrain. Include genuine zero-height ground. Verify Smooth and Path preserve a flat boundary and still smooth real slopes. |
| Next | Raise a flat tile twice. An [NPC](../src/editor/simulation.rs#L101) can enter across the 0.50 ledge while the [player](../src/architecture.rs#L78) stops. On a flight the player reaches the landing, but the NPC rejects adjacent stair cells whose centres differ by 0.75. | Check the seam and the continuous route for each mover. Show player access and NPC access separately until routing can also change storeys. Simply copying the player's step limit into the NPC centre test still breaks stairs. |

## Where the current house model runs out

The [outdoor inn](../docs/how-to/authoring.md#build-the-tavern-exterior) is a solid exterior with a separate playable map. Its [facade](../src/editor/world.rs#L259) belongs to a door. The [renderer](../src/editor/view/timber.rs#L6) looks for equal wall runs on both sides of that door and then complete rows behind it. The search covers at most 13 tiles across and 13 deep, including the front. Auto also depends on the [door link](../src/editor/view.rs#L952). A barrel can switch on the inn sign.

Separate houses with clear gaps can work well. The ambiguity appears when walls touch. In this plan each letter is a solid timber cell and D is a door. The editor only sees timber and doors.

```text
    North
    AADAA     A faces north
    AAAAA
    AAAAA
    AAAAA
    BBBBB     intended property line between rows 4 and 5
    BBBBB
    BBBBB
    BBDBB     B faces south
```

With explicit Timber and facing, both doors generated roofs seven rows deep over two intended four-row buildings. This same plan could also mean one eight-row building with two entrances. Adding three columns to one side left the first roof unchanged. Removing one outer wall cell in its first backing row stopped that roof from generating entirely. These checks measured emitted geometry.

**The missing information is which cells belong to each building.** Moving a door should move the entrance. Extending the kitchen should change the roof. Those are separate edits.

## Two workflows to prototype

### 1. Terrain → Level pad

Drag a rectangle. Sample a height from the approach or enter it. Preview the exact flat area, the corners it shares with neighbours and an optional transition around the outside. Mark locked corners, new steep edges and inadequate clearance beneath existing decks. Offer one Apply and one Undo. A pad that cannot be made level should identify the conflict before changing any corner.

Keep Flatten for freehand shaping. Its sampled target, circular falloff and protected corners make it hard to guarantee a rectangular foundation. Show terrain height, floor offset and resulting walking elevation together when they differ. Today the [Terrain](../src/editor/ui/terrain_panel.rs) and [Floors](../src/editor/ui/floors.rs) inspectors can both say “Elevation” and give different numbers.

### 2. Building → House

Start in the existing Plan. Let a creator draw a footprint **before** choosing a door. Offer Level pad on an uneven site and show a roof preview immediately. Pick the front edge, place a door anywhere along it, then choose materials and a sign. Give entrance linking a separate step, with a way to test the return trip.

| Creator wants | Suggested operation |
| --- | --- |
| A row of shops | Draw two independent footprints sharing a boundary. Resize one without changing the other. |
| An inn with a kitchen wing | Choose **Add wing** on the selected inn. Start with adjoining rectangles and separate roof sections. Preview the join and omit internal eaves. |
| Two doors into one inn | Keep one footprint and roof. Give each door its own link, landing and behavior. |
| A playable hall on this map | Use a hollow perimeter with real floors, openings and stairs. Keep a solid linked exterior as a separate choice. |

Store explicit ownership of roof sections and their style on the map. Keep wall materials on cells and links, locks and events on doors. Derive roof faces from the sections. Picking a wall or roof should reveal the footprint and picking a door should still reach its behavior. If a manual edit invalidates a section, highlight the affected cells and offer to reshape or detach it. Avoid maintaining a second copy of the collision map.

Start with single rectangular linked exteriors. Test adjoining buildings and a second door before adding wings. Defer intersecting gables and arbitrary roof outlines. A same-map house on a hill also needs the elevation work below.

## Stairs, bridges and raised sites

Ground can rise many storeys. [Floor +1](../src/architecture.rs) starts at absolute +3, exactly where the starter bridge needs it. On a flat +3 site that is ground height. A [Ground flight](../src/editor/building.rs#L102) rejects even a perfectly level +3 pad because it requires zero terrain under its run. Leveling alone cannot solve this.

Keep the current storey spacing for the first prototype. Show the absolute elevations of both ends and explain a mismatch. For a later same-map hillside house, test a local foundation elevation with floors relative to that base. Preserve the bridge case where a deck deliberately meets terrain. Check every consumer of height, including movement, picking, cutaways, lighting and headroom, before adopting that model.

For stairs and ramps, extend the [existing footprint preview](../src/editor/ui.rs#L787) to distinguish the lower run, upper cut, landing and conflicts. Select and remove the flight as a unit. For a bridge, try selecting two banks and a width, then preview deck height, openings, underside clearance and automatic rails. Generate ordinary editable cells. Start with level banks and explain incompatible spans. Keep decks, openings and edges available for manual work.

## Order of work

1. Protect authored content and fix height and terrain inconsistencies. Share the same proposed changes between preview and commit. Let a paint stroke skip visibly protected cells. Treat a pad, house or flight as one operation.
2. Prototype Level pad and one rectangular house together. Build two neighbouring shops on a hill, move a door off centre, add a rear exit and change one roof. Undo, reload and verify both return trips. Inspect all three perspectives.
3. Try an attached wing and a bridge across a dry channel. Walk above and below it. Use these scenes to decide how much automated construction earns its place. Keep the existing Tavern gallery as the independent test for stacked rooms.

**Verification.** Reviewed the editing commands, saved model, generated geometry, movement, guides and existing screenshots. Seven temporary probes covered the six table cases and roof geometry. Removed the probes and ran `cargo test --locked --lib` on the unchanged source. 168 passed and 30 were ignored. No fresh GPU renders or interactive usability sessions were run.

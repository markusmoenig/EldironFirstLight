---
title: Rebuild the starter world
sidebar_label: Starter plans
description: Build the Overland bridge, fences, timber tavern, return doors, Crypt, Cellar and Vault from a blank project.
---

import useBaseUrl from '@docusaurus/useBaseUrl';

Want to try just the bridge? [Draw a small crossing](#bridge) on a fresh outdoor map. To rebuild all five maps, keep the <a href={useBaseUrl('/starter-plans.txt')}>printable floor plans and placement list</a> open beside the editor. The plans give the tile under every wall and object, plus light settings, doors and behavior assignments.

## Start with an empty world

1. Choose **File → New Blank Project** or **Map → Manage → New blank project**. You get one empty map, the stock brushes, actor, item and spell libraries and reusable behaviors. **New Project → Starter World** opens the complete example.
2. Open **Map**, click the name, type **Overland** and press **Enter**. Choose **Manage → Build Overland valley**. The editor lays out the hills, river, trees, cemetery, bridge and tavern exterior. The Crypt gate and both tavern doors start as local doors. You can edit the result or undo it in one step.
3. Use **+ Map** to add **Crypt**, **Cellar**, **Vault** and **Tavern**, in that order. Leave these four as interiors. The first map in the strip opens when you load the project.

In **Plan**, hover over a tile to read its X and Z in the lower right. X increases to the east and Z to the south. Use **Tiles** and search for a number such as `#177`. Press **/** again to start a fresh search. **Fit** brings the whole map back into view.

## Shape Overland without the generator

If you prefer to place everything yourself, skip **Build Overland valley**. Make the first map **Outdoors**. Use **Room** to fill X −15 through 15 and Z −13 through 21. Zoom out first and press **Fit** after drawing.

1. Open **Terrain → Corner height**. The first tables in the plans give the height of every grid intersection. Enter these before you cut openings or place walls. The last row and column run one past the tiles.
2. Open **Build → Bridges**. Set **Width** to three tiles and drag from (0, 10) to (0, 4). The tool cuts both banks and lays the deck on Floor +1. The [bridge remains editable](./floors.md#edit-bridge) on Ground.
3. On Ground, choose **Terrain → Paint**, set **Radius** to 1 and turn on **Auto rock on cliffs**. Paint the ground grid from the plans. Close Terrain and [draw the tavern](#build-the-tavern-exterior) before adding the other walls, props, lights and Crypt gate.
4. Choose [Terrain → Water](./terrain.md#water), click (−3, 7), set **Level** to **2.25** and click **Apply**. Set the arrival and link the doors on Ground. The optional exercise below explains the layers of the crossing.

## Build the bridge by hand {#bridge}

For a shortcut, use [Build → Bridges](./floors.md#span). The steps below explain the individual layers. For this exercise add a separate empty map and choose **Map → Outdoors**. Skip it if you already have the generated bridge.

1. In **Plan**, press **R** and draw seven tiles across and seven down.
2. Under **Terrain → Raise**, set Radius to 1 and Strength to 100%. Drag across the entire north row three times, releasing after each pass. Repeat on the south row. The banks now reach height 3, level with Floor +1.
3. Close Terrain. Open **Build → Floors & levels → Opening**. Remove the middle three tiles of rows two and six. Keep the three rows between them intact for the lower path.
4. Choose **+ Above → Deck**. Drag a three-wide strip from row two through row six. Its ends cover the holes in Ground. Use Red Planks `#105` for the deck.

```text
Ground        Floor +1
BBBBBBB       .......
gg...gg       ..DDD..
ggggggg       ..DDD..
ggggggg       ..DDD..
ggggggg       ..DDD..
gg...gg       ..DDD..
BBBBBBB       .......
```

**B** is a raised bank, **g** is lower ground, **D** is deck and a dot is empty space on that floor. Walk north along the bridge, then east under it. On Overland the deck covers X −1 to 1 and Z 5 to 9.

The ten railing sections come from the drops along the sides. Automatic rails appear on flat edges above a lower open space. They stop where a matching surface meets the deck. Outdoor Ground and inclines skip automatic rails. **Build → Walls & fences → Open** hides a section. **Auto** restores it. A steep drop still stops the player.

## Add a garden fence

<Screenshot file="fencing.png" alt="A timber fence beside the tavern path with separate Posts and Boards choices in the fence inspector." />

On Overland, open **Build → Walls & fences**, choose **E** and **Fence**. For the example above, select **Posts** and choose Dark Wood (`#211`), then **Boards** and Wood Slats (`#207`). Drag from (3, 0) to (3, 1). Repeat from (3, 3) to (3, 4). This leaves the path at Z 2 open. Try **Railing** or **Low wall** on the same run. To return to the starter layout, select **Auto**, click **Reset** and repaint both runs. You can also [sample materials from an existing edge](./floors.md#edge-tiles).

## Build the tavern exterior

Open **Starter World → Overland**, switch to **Plan + 3D** and pick the isometric cube in the upper left. Open **Build → Houses**. Click the hall or wing in the small plan. The panel identifies the wing and shows **Shared L-shaped roof** for both sections. [Drag the left edge of the wing](./floors.md#edit-house) inward one tile to shorten it, then undo. Change **Rise** to see the whole roof move together.

<Screenshot file="tavern-add-wing.png" alt="Add wing is active. The blue square touches the upper left edge of the gold hall in Plan. In 3D a single timber roof turns around the courtyard." />

To recreate the screenshot on clear ground, draw the long arm first.

1. Choose **Draw house**, set **Front faces** to **N** and keep **Solid exterior**. Drag from (6, −4) to (9, 4) in Plan. The gold rectangle is four tiles wide and nine long. The starter site is at height 3.
2. Choose **Roof** and pick Red Planks (`#105`) in **Tiles**. Use **Add door** at (6, 2) on the west wall. To reselect the hall, click **Select house** and pick a wall.
3. Click **Add wing**. Drag from (2, −4) to (5, −1), immediately left of the hall. Line up the top edges. The blue square touches the hall along four tiles, matching its width. Wait for **L-shaped roof** in the preview, then release.
4. Select a wall in the wing and choose **Add door** at (4, −1). Both doors face the courtyard. [Link them to Tavern](#links) and enable **Walk in or use door**. The [house tool](./floors.md#houses) builds the exterior. Draw the playable rooms on the Tavern map.
5. Place Barrel (`#469`) at (5, 0) and (5, 4), Cask Standing (`#708`) at (3, 0) and Wall Torch (`#294`) at (5, 3) and (2, 0).

<Screenshot file="timber-house.png" alt="The tavern courtyard from the road. A single roof bends around the cask room on the left and the main hall on the right." />

To change the trade, select the main door and open [**Doors & arches → Materials…**](./floors.md#building-materials). Try Reinforced Door (`#390`), Carved Wood (`#223`) for trim, Ivory Window (`#155`) for windows and Green Potion (`#427`) for the sign. The door still leads to Tavern.

## Lay out the interiors

Follow the key above each floor grid. Draw rectangles with **Room**, paint the floor materials, then add walls and objects. A dot means no floor there. **Opening** cuts excess floor away. A one-tile doorway outside the main grid of a room needs its own tile. The surrounding walls of interior rooms appear automatically.

The chairs at (10, −1) in the Crypt and (5, 4) on Tavern Floor +1 face **North** toward their tables. After placing each chair, choose **Select**, click the chair and press either [90° button](./artwork.md#rotate-prop) twice.

In **Crypt**, open **Map → Ceilings**. Click **Ceiling tile** and choose `#171` in **Tiles**. Set **No beams** and keep the height at **2.50**. This gives every room a stone ceiling, including the timber-floored guard post. See [ceilings](./floors.md#ceilings) for room overrides.

For the [wide arch](./floors.md#openings), place Oak Door (`#389`) at (0, −4). Leave (−1, −4) and (1, −4) empty. Open **Build → Doors & arches**, click the door, choose **Arch** and press **+** twice under **Passage width**. The editor adds both side tiles and fits a pair of doors to the arch.

For Tavern, draw the main hall from (−6, −6) to (6, 5) and apply **Double height** only to the hall. Draw a normal-height cask room from (−12, 0) to (−8, 4). Add one floor tile at (−7, 4) to connect it to the hall. Place the side door at (−10, 5) and the main door at (0, 6), each on its own floor tile. Add the gallery on Floor +1 and the basement on Floor −1. Leave the stair runs and ramp clear until the floors are in place.

- In **Stairs & ramps** on Ground, place two **N** stairs at (−4, 0) and (−3, 0).
- On Floor −1, place an **N** ramp at (5, 4). It cuts through Ground and lands at (5, 0).
- Add the fireplace, torches and furnishings from the plans. Select each light to set its radius, intensity, tint and flicker. The fireplace supplies its own flame.

For exact behavior assignments, place the pictures from **Tiles** first. Press **V**, click the object and use the arrows under **Behavior → Object**. Assign **Open chest** to the two Crypt chests, **Unlock door** to the local east door, **Talk to Warden** to the skeleton and **Talk to Innkeeper** to the figure by the fire. The numbers in the plans give the placement order. Leave the red knight at (8, 1) as a picture. The Scout stays in the actor library. See [behavior graphs](./behavior.md) to edit the events.

The blank project already includes the Innkeeper’s appearance. Check the rig and set the two world-specific lines in the shared actor events before you test.

- **Actors → Warden → Shared events → On Interact**. Change the greeting to *The brass key fits the east door.* In the graph, click the output of **On Interact**, insert **Drain HP** before the greeting and set the amount to 6. Choose **Apply**.
- **Actors → Innkeeper → Rig**. Select **Humanoid**, open **Character Creator**, choose the **Innkeeper** preset and apply it. The same look appears by the fire and in [dialogue and trade](./libraries.md#try-the-innkeepers-graph).
- **Actors → Innkeeper → Shared events → On Interact**. Set the question to *Need a lantern for the crypt?* Keep its existing replies and actions.

## Set arrivals and styles

On each map, move the camera to the arrival tile and face the indicated direction. With no door selected, use **Map → Set arrival at camera**. All five arrivals are on Ground. Keep the project style on First Light.

| Map | X, Z and facing | Map style | On entry |
| --- | --- | --- | --- |
| Overland | 0, 16 north | Inherit | Blend 1.4 s |
| Crypt | 0, 1 north | First Light | Fade 1.2 s, second swatch |
| Cellar | −7, 0 east | Classic | Fade 0.8 s, third swatch |
| Vault | 0, 4 north | Gothic | Blend 1.6 s |
| Tavern | 0, 4 north | Hearthlight | Fade 0.8 s, third swatch |

For **Hearthlight**, open **Map → Edit** on Tavern while it inherits First Light. Duplicate the style and rename it. In **Rendering**, set Ambient to 160. Click the first ink and enter `#FFE2C9` in **Hex**, then set the second ink to `#9B6244`. In **Atmosphere**, set Fog to 20, Fog reach to 155, Vignette to 68 and Glow to 110. Click a value to type it. Choose **Apply**.

## Link the ten doors {#links}

Select each door in Plan, open **Map** and choose the destination first. For a custom return, click **Map arrival…**, type X and Z, then change the facing with the arrows. Keep the floor at zero. You can also [mark a landing with the camera](./maps.md). Enable **Walk in or use door** for all four trips between Overland and Tavern.

| Source door (X, Z) | Destination | Landing |
| --- | --- | --- |
| Overland (−5, −4) | Crypt | Map arrival |
| Crypt (0, 8) | Overland | −5, −2 south |
| Overland (6, 2) | Tavern | Map arrival |
| Tavern (0, 6) | Overland | 4, 2 west |
| Overland (4, −1) | Tavern | −10, 3 north |
| Tavern (−10, 5) | Overland | 4, 1 south |
| Crypt (−13, 0) | Cellar | Map arrival |
| Cellar (−9, 0) | Crypt | −10, 0 east |
| Crypt (13, 0) | Vault | Map arrival |
| Vault (0, 7) | Crypt | 10, 0 west |

Save, reopen and [walk the route](./first-walk.md). The main exit faces west along the road. The side exit faces south into the courtyard. Leaving the Crypt should put you near the graves facing south.

---
title: Houses, bridges and galleries
sidebar_label: Houses, floors and bridges
description: Level a site, draw a house with wings and build a bridge. Edit stairs, roofs, ceilings, arches, double doors, fences and railings.
---

## Choose a building task

On Overland, **Terrain** shapes the land and **Build** opens the building tools. **Build** is available on every floor, indoors and outdoors. On outdoor **Ground**, choose **Houses** to select or draw a building, or **Bridges** to [span a channel](#span).

<Screenshot file="build-tools.png" alt="The Build menu beside the starter tavern, with a picture and short description for each building task." />

To change the tavern roof, choose **Houses** and click a wall in Plan. To edit the sign, choose **‹ Tools → Doors & arches** and click the door. **‹ Tools** returns to the list and **Done** closes it.

On maps with multiple floors, use **‹** and **›** beside the floor name to move down or up. These arrows work even when Build is closed. To create the first upper floor or basement, choose **Build → Floors & levels → + Above** or **+ Below**. The selector appears as soon as you add the floor.

## Build a house with a wing {#houses}

Start on an outdoor map in **Plan + 3D**. On a blank map, choose **Map → Outdoors** and draw a large patch of ground with **Room** first. Choose **Build → Houses**.

<Screenshot file="house-wing.png" alt="A timber inn with a lower wing, two doors and independent gables. The plan outlines the selected section in gold." />

1. Choose **Draw house**. Set **Front faces** to **S** for a gable facing the road to the south. Keep **Solid exterior** for a building that will [link to another map](./maps.md). Click it to choose **Walk-in room** for a playable interior on this map.
2. Drag a seven-by-six rectangle over clear ground. The tool [levels the site](./terrain.md#pad) and draws the roof. Each side can be 3 to 64 tiles long. Release in Plan to build. Undo reverses the whole operation.
3. Click **Add door**, then click an outer wall away from a corner. For a solid exterior, use **Map** to link the door to its interior. A walk-in room has a local door you can open in Play.
4. Select a wall of the house. Choose **Add wing** and draw a four-by-four rectangle touching the side of the house. Leave the entrance clear. The wing shares the foundation and house number. Give it a second door. To connect two walk-in rooms, cut a passage through both adjoining walls using **Doors & arches → Arch**.
5. Select either section. Switch **Gable** to **Flat** or **None**, rotate the front or change the rise. Click **Roof**, **Gable** or **Trim**, then choose a picture in **Tiles**. **Doors & arches → Materials…** on a door still controls its own windows, sign and details.

**For one L-shaped roof**, start with a gabled hall longer than it is wide. Choose **Add wing**, match the hall’s width and line up one end. In the [starter tavern](./authoring.md#build-the-tavern-exterior), the wing touches the first four tiles of a four-by-nine hall. Look for **L-shaped roof** before you release. **Rise**, **Roof**, **Gable** and **Trim** are shared. Rotating one ridge or changing one section to a flat roof separates them. A narrower wing or one set midway along a wall has its own roof.

**Draw house** starts a separate building, even beside another one. **Select house** returns to picking. Select a door to **Move door** along the outside of the same house. Its link and behavior move with it. Check the return landing on the other map separately. Select a wall to add another door.

### Move or resize a house in Plan {#edit-house}

On **Overland**, open **Build → Houses → Select house**. Click the short wing of the tavern in Plan. The gold outline shows which section you can edit. The panel shows its dimensions and whether it shares the roof.

<Screenshot file="tavern-edit-wing.png" alt="The selected cask room has four square corner handles and four short edge handles. A turquoise outline marks the main hall." />

- **Drag inside the main house** to move the whole building with its wings, doors, furnishings and upper floors. The foundation keeps its height. The old site stays level.
- **Drag inside a wing** to reposition that section. Keep it against its adjoining walls and leave entrances clear.
- **Drag an edge** to change one dimension, or **drag a corner** to change both. Try pulling the left edge of the tavern wing one tile to the right. The wing shrinks to three by four tiles and keeps the shared roof.

<Screenshot file="tavern-resize-wing.png" alt="The green three-by-four wing preview keeps the hall and wing joined under one timber roof." />

In **Plan + 3D**, check the shape of the roof as you drag. Green means the edit fits. Red shows a conflict. Read the message above the plan for the reason. Release to apply a valid change in one undo step. Press **Escape** or release outside Plan to cancel.

A single timber door follows its wall. Move it first if the new corner would cut through it. Another floor, a framed opening or an occupied tile can block a resize. An explicit return point on another map stays at its original coordinates. Check the route after moving a linked entrance.

**Detach roof** removes the selected section and its foundation protection. The walls and doors stay on the map.

### Add a floor on a hill

For a walk-in house, start with at least eight tiles of depth. On Ground select the section and choose **Build Floor +1**. This fills in the upper room three tiles above the pad. A house at +3.25 has an upper floor at +6.25. Switch back to Ground and place a flight using **Stairs & ramps → Stairs** with all five squares inside the room. Check the route in Play.

## Edit the starter bridge {#edit-bridge}

Open **Overland** in **Plan + 3D**. On **Ground**, choose **Build → Bridges**. When a map already has a bridge, **Select bridge** is active. In Plan, click anywhere inside the turquoise outline, including either bank. The whole crossing turns gold.

<Screenshot file="edit-bridge.png" alt="The selected bridge in Plan with square handles on both banks and a narrow handle on each side." />

- **Drag either square end handle** along the bridge to change its length. The opposite bank stays fixed. Try pulling the top handle one tile north toward the tavern.
- **Drag a side handle** to widen or narrow the deck equally on both sides. Pull a handle one tile inward to turn the starter bridge into a footbridge one tile wide. You can also set **Width** in the panel.
- **Drag the middle of the deck** to move the whole bridge. Both ends need clear, level ground at the same height.

<Screenshot file="extend-bridge.png" alt="The north handle dragged one tile toward the tavern. The green outline shows a valid six-by-three crossing and orange outlines mark the three new cuts." />

Green means the crossing fits. If you see red, check the message above the plan. Release to apply a valid change in one undo step. Press **Escape** or release outside Plan to cancel. Moving or shortening a bridge restores the ground where the old deck cut into the banks.

When the deck is level with the banks, [the ground texture extends onto the first planks](./terrain.md#joins). Paint the bank in Terrain to change the approach.

### Adjust the selected bridge
- Adjust **Height** to raise or lower the deck by a quarter tile relative to the banks. This keeps the step walkable. The panel shows the deck dimensions and the least clearance above the ground or [water](./terrain.md#water). The starter bridge has 0.50 tiles of air above the river.
- Choose **Deck**, **Posts** or **Boards** and pick a tile on the left to change the material across the bridge. Choose **None** to remove the side railings.
- **Delete bridge** removes the deck and restores the ground cut out of the banks. If a move or deletion would remove an object or event on the deck, clear it on **Floor +1** first.

## Span two banks {#span}

Draw a seven-by-seven outdoor patch. Use **Terrain → Level pad** at height 3 with **Blend** at zero on the first and last rows. Keep the channel between them low.

1. On **Ground**, open **Build → Bridges**. Choose **Draw bridge**. It starts automatically on a map with no bridges. Set **Width** to three tiles. Widths of 1, 3, 5 and 7 keep the deck centred on your drag.
2. Click **Deck** and choose a tile on the left. For **Side railings**, choose **Auto** for exposed drops, **Always** for both sides or **None** to leave the sides open. You can choose separate tiles for **Posts** and **Boards**.
3. In Plan, drag straight from the centre of one bank to the centre of the other. Both ends must be clear and level at the same height across the full width. Green marks the banks. Orange outlines show where the bridge will cut into the ground.
4. Check the preview before releasing. It shows deck size, height, minimum clearance over the remaining ground and the number of tiles to cut. The crossing below has 2.75 tiles of clearance. You need at least 1.75. If the preview turns red, check the message for an obstruction or uneven bank.

<Screenshot file="draw-bridge.png" alt="A three-tile-wide plank bridge preview in Plan + 3D. Green rows mark the banks and orange outlines show six cuts." />

Release to build on **Floor +1**. The new bridge stays selected for editing. Choose **Draw bridge** again to start another crossing with the same settings. **Reset bridge settings** restores the default width, height, tiles and railings for drawing.

Walk across, then walk under the deck. To edit individual planks or [railings](#edge-tiles), switch to **Floor +1** and open **Build → Walls & fences**. Decks built tile by tile in the [manual bridge exercise](./authoring.md#bridge) remain individual tiles.

## Explore the starter gallery

Open **Tavern** in the bottom map strip. Use the right arrow to see more maps. Switch between **Ground** and **Floor +1** to see how the gallery overlaps the hall.

<Screenshot file="gallery.png" alt="Looking across the upper gallery in the tavern." />

## Change a dungeon ceiling {#ceilings}

Use [first person](./perspective.md) to inspect the ceiling. The 2.5D and isometric cameras hide it automatically.

Open **Crypt**, switch to **Plan + 3D** and drag upward in the 3D view to look at the stonework. Click **Map → Ceilings** beside the map name. The Crypt uses stone tile `#171`, a height of **2.50** tiles and **No beams**.

<Screenshot file="crypt-ceiling.png" alt="The Crypt in Plan + 3D with the stone ceiling and map settings visible." />

Click **Ceiling tile** and choose artwork in **Tiles**. Press **/** to find a tile by number. The change applies immediately to rooms using the map default. The tile contributes its first frame. You can use the same picture for a floor and a ceiling and change the ceiling assignment independently.

### Give one room beams

1. Choose **Paint individual rooms** or open **Build → Ceilings**. The right sidebar now edits a brush. The plan shows the ceiling of the current storey.
2. Change **No beams** to **Parallel beams** or **Crossed beams**. Select **Beam tile** and choose wood `#105` from **Tiles**. Click the direction button to run parallel beams north–south or east–west. Crossed beams run both ways.
3. Set **Spacing** between 1 and 8 tiles. A spacing of 2 runs beams along every other row or column. Adjacent strokes line up on the same grid. Leave at least **2.50** tiles of clear height for beams.
4. Choose **Paint** and drag across the room in Plan. Gold outlines mark local settings. Hover over a square to see its tile number and height. A stroke leaves walls, stairs and ramps alone.

<Screenshot file="ceiling-brush.png" alt="A gold rectangle on the ceiling plan marks a room with crossed timber beams under the stone ceiling." />

Choose **Sample** and click an existing ceiling to load it into the brush. To remove a local ceiling, choose **Inherit** and drag across the same squares. **Map defaults** returns to the map controls.

### Raise the roof or open it

The height arrows move in quarter tiles between 1.75 and 8.00. **Build → Floors & levels → Higher** and **Lower** adjust existing heights by one step. **Double height** sets a hall to 5.50 tiles. The floor above always limits the available space.

In **Build → Ceilings**, click **Closed ceiling** to switch to **Open ceiling**. Paint an opening on the plan. Blue squares indicate an opening. If a floor lies above, you see its underside. For a skylight, make sure there is no floor above that spot. Switch to **Floor +1** and use **Build → Floors & levels → Opening** to cut through an empty section of upper floor if needed.

<Screenshot file="ceiling-open.png" alt="The sky through a rectangular opening in the Crypt. Blue squares on the plan show where the ceiling was removed." />

An opening shows the current sky while the room keeps its interior lighting. Outdoors already has open sky. Use the room brush to put a local ceiling over a sheltered area.

## Make room for the stairs

1. In **Plan** on an interior map, press **R** and draw a room at least eight cells deep in an empty area.
2. Click **Build** at the top right.
3. In **Floors & levels**, choose **Double height** and drag across the hall. This raises the ceiling to make room for a second level.
4. Choose **‹ Tools → Stairs & ramps**. Set the direction to **N** and select **Stairs**. Place the first step in the south half of the room. Leave four clear cells to its north.

The flight occupies four tiles, opens the ceiling above and creates a landing on the fifth tile. Choose **Ramp** for a continuous slope. The preview marks the landing in green and outlines upper tiles to be cut in orange. Red means the flight is blocked. Clear any events, objects or barriers in the way and check headroom.

To change a flight, open **Stairs & ramps**, choose **Select stairs or ramp**, click a stair or ramp tile, set the direction and choose **Move flight**. Click the new foot in Plan. **Remove flight** levels the run. Both operations leave the old upper opening and landing in place. Fill unwanted holes with **Deck**. Use **Undo** to restore the previous layout.

## Extend the landing

Switch to **Floor +1**. Choose **‹ Tools → Floors & levels → Deck** to extend the landing sideways over the hall. Leave part of the room open so you can look down. Dim tiles show the adjacent level. Use **Opening** to remove an unoccupied section of deck.

Return to **Ground**, move the camera to the foot of the stairs, then walk up in **3D**. Check that you can also walk beneath the gallery. Drops block movement.

## Walls, fences and railings

Open **Build → Walls & fences**. To use a surface as a solid wall or a floor, choose **Wall** or **Floor**, select a tile from **Surfaces** and drag a rectangle. The Wall tool skips occupied cells. In ordinary Place mode, **Timber Frame** (`#252`) paints a wall.

For an edge, choose **N**, **E**, **S** or **W**. Pick **Railing**, **Fence** or **Low wall**, then drag across the plan. Only the chosen side of the rectangle gets a barrier. Characters cannot walk through it from either side. Paint from the other side to replace the same barrier. These tools skip walls and stair or ramp tiles.

**Open** removes the barrier and suppresses automatic rails. **Auto** follows the shape of the drop. Try the [seven-tile bridge](./authoring.md#bridge) to see why the ends stay open.

### Choose the posts and boards {#edge-tiles}

<Screenshot file="fencing.png" alt="A fence made with Dark Wood posts and Wood Slats boards. The Boards swatch is selected in Walls & fences." />

1. Pick **Fence**. Click **Posts** in the right sidebar, then choose Dark Wood (`#211`) in **Tiles** on the left.
2. Click **Boards** and choose Wood Slats (`#207`). The two pictures show which tiles the brush will use. Press **/** to search by number. Press **/** again for a fresh search.
3. Choose a compass direction and drag in Plan. Paint over an existing stretch to change just that stretch. One undo reverses the stroke.

**Railing** and **Auto** each have their own post and board choices. To change one section of the starter bridge, switch to Floor +1, choose **Auto** and paint along that edge. Use [Bridges](#edit-bridge) to change both sides together. The rail still disappears where the deck meets a bank. **Low wall** uses one **Wall tile**.

To match an existing fence, choose the compass direction, press **Sample** and click the tile bordering that side. Sampling copies the kind and both materials into the brush. You can sample from the opposite tile by reversing the direction. **Reset** restores the current brush’s original artwork. Repaint the edge to apply it.

Painted edges save with the map. The current brush choices are temporary. Picking a different post leaves earlier strokes alone.

## Build an arch or lintel {#openings}

Open **Crypt** in **Plan + 3D**. Click **Build → Doors & arches** and select the door at (0, −4) in Plan. Try the **−** and **+** buttons under **Passage width**. The door changes from a single leaf to a pair as you widen the passage.

<Screenshot file="openings.png" alt="A three-tile arch in the Crypt with the opening shape and passage width controls visible in the door inspector." />

To build your own passage, start with a level floor and room on either side.

1. Open **Build → Doors & arches**. Select a wall, a bare floor tile or a door in Plan.
2. Choose **Arch** for a curved top or **Lintel** for a straight one. Cutting a wall leaves a floor under the opening. An indoor door set to **Auto** already has an arch. For a timber or outdoor stone entrance, use the **Entrance** arrows to switch to **Arch** or **Lintel**.
3. Set **Front faces** while the opening is one tile wide. Doors swing away from this side. A north or south facing opening widens east first, then west. An east or west facing opening widens south first, then north.
4. Increase **Passage width** to two or three tiles. The editor can cut through side walls and fill gaps in the floor. Clear any objects in the way first. Click any part of the opening to select it. Narrow it to one tile to rotate it.
5. Leave the passage open or place a tile from **Doors** on the original square. Both leaves share the same lock, events and map link.

Narrowing restores the side walls. **Remove frame** leaves the original square open and keeps any door and link there. To keep the arch and remove the door, use **Erase** once on the door. Use **Undo** to restore the original cut.

## Dress a doorway

On the [starter tavern](./authoring.md#build-the-tavern-exterior), open **Build → Houses** and select a section in Plan to edit its roof and gable. For the windows and inn sign, open **Doors & arches** and select a door. Each door has its own settings.

You can also paint a solid timber building by hand. **Auto** recognizes a linked door centered on a timber wall with a solid row behind it. A five-tile frontage gets windows and a barrel in front adds a mug sign. For this kind of building, **Doors & arches** also controls the roof.

### Choose building materials {#building-materials}

With the door selected, open **Doors & arches → Materials…**. Pick a part on the right and click a tile on the left. The change appears immediately on that entrance. Try **Plan + 3D** so you can check the result from the road.

<Screenshot file="house-materials.png" alt="The courtyard with a reinforced door, ivory windows and a green potion sign selected in Materials." />

| Part | Where it appears |
| --- | --- |
| Door | The actual door. Choose from **Doors** to keep the link, arrival and behavior. |
| Roof and Gable | Roof covering and triangular end. For houses drawn with **Houses**, select the section there to change these tiles and the roof trim. |
| Infill and Trim | Panel above the doorway, beams, frames and eaves. |
| Window, Panes and Sill | Window tile, four bright inserts and the ledge beneath. Switch **Panes off** if the artwork already contains its own glass. |
| Sign and Backing | Emblem and the board beneath it. Try Green Potion (`#427`) for an apothecary. |
| Stone and Arch | **Stone** covers the portal or wall above an opening. **Arch** supplies the blocks for both shapes. The default wall (`#171`) supplies several different stones. For a custom tile, draw a single block. |

If a part is hidden, use **Back** to check the entrance, roof, windows and inn sign. A flat roof hides the gable. To build a timber-style roof over other wall tiles, choose **Timber** for the entrance and keep the footprint solid. Use **Walls & fences → Wall** to paint the outer walls themselves.

**Reset tile** restores the selected part. Click the highlighted part again to clear the selection and reveal **Reset all**. This restores that doorway’s decorative materials and pane setting. The door itself, the shape controls and the link stay in place. Use **Undo** to reverse a door swap.

Choosing a tile changes the assignment on this entrance. [Pasting artwork](./artwork.md) replaces the tile wherever the project uses it.

## Adjust headroom

One storey is three tiles high. **Raise** and **Lower** move the floor by a quarter tile. Indoor ceilings have separate controls. The editor rejects changes that leave less than 1.75 tiles of headroom.

Open **Build → Floors & levels** and use **+ Above** or **+ Below** to add a storey. For an entrance to a different map, [link the doors](./maps.md) instead.

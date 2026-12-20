---
title: Building a gallery
sidebar_label: Floors, stairs and ceilings
description: Change dungeon ceilings, paint beams and open skylights. Build arches, double doors, stairs, a gallery, roofs, fences and railings.
---

Open **Tavern** in the bottom map strip. Use the right arrow to see more maps. Switch between **Ground** and **Floor +1** to see how the gallery overlaps the hall.

<Screenshot file="gallery.png" alt="Looking across the upper gallery in the tavern." />

## Change a dungeon ceiling {#ceilings}

Use [first person](./perspective.md) to inspect the ceiling. The 2.5D and isometric cameras hide it automatically.

Open **Crypt**, switch to **Plan + 3D** and drag upward in the 3D view to look at the stonework. Click **Map → Ceilings** beside the map name. The Crypt uses stone tile `#171`, a height of **2.50** tiles and **No beams**.

<Screenshot file="crypt-ceiling.png" alt="The Crypt in Plan + 3D with the stone ceiling and map settings visible." />

Click **Ceiling tile** and choose artwork in **Tiles**. Press **/** to find a tile by number. The change applies immediately to rooms using the map default. The tile contributes its first frame. You can use the same picture for a floor and a ceiling and change the ceiling assignment independently.

### Give one room beams

1. Choose **Paint individual rooms** or open **Floors → Ceilings**. The right sidebar now edits a brush. The plan shows the ceiling of the current storey.
2. Change **No beams** to **Parallel beams** or **Crossed beams**. Select **Beam tile** and choose wood `#105` from **Tiles**. Click the direction button to run parallel beams north–south or east–west. Crossed beams run both ways.
3. Set **Spacing** between 1 and 8 tiles. A spacing of 2 runs beams along every other row or column. Adjacent strokes line up on the same grid. Leave at least **2.50** tiles of clear height for beams.
4. Choose **Paint** and drag across the room in Plan. Gold outlines mark local settings. Hover over a square to see its tile number and height. A stroke leaves walls, stairs and ramps alone.

<Screenshot file="ceiling-brush.png" alt="A gold rectangle on the ceiling plan marks a room with crossed timber beams under the stone ceiling." />

Choose **Sample** and click an existing ceiling to load it into the brush. To remove a local ceiling, choose **Inherit** and drag across the same squares. **Map defaults** returns to the map controls.

### Raise the roof or open it

The height arrows move in quarter tiles between 1.75 and 8.00. **Floors → Height → Higher** and **Lower** adjust existing heights by one step. **Double height** sets a hall to 5.50 tiles. The floor above always limits the available space.

In **Floors → Ceilings**, click **Closed ceiling** to switch to **Open ceiling**. Paint an opening on the plan. Blue squares indicate an opening. If a floor lies above, you see its underside. For a skylight, make sure there is no floor above that spot. Use **Floor +1 → Height → Opening** to cut through an empty section of upper floor if needed.

<Screenshot file="ceiling-open.png" alt="The sky through a rectangular opening in the Crypt. Blue squares on the plan show where the ceiling was removed." />

An opening shows the current sky while the room keeps its interior lighting. Outdoors already has open sky. Use the room brush to put a local ceiling over a sheltered area.

## Make room for the stairs

1. In **Plan** on an interior map, press **R** and draw a room at least eight cells deep in an empty area.
2. Click **Floors** at the top right. On a map with several levels, the button shows the current floor.
3. In **Height**, choose **Double height** and drag across the hall. This raises the ceiling to make room for a second level.
4. Set the direction to **N** and select **Stairs**. Place the first step in the south half of the room. Leave four clear cells to its north.

The flight occupies four tiles, opens the ceiling above and creates a landing on the fifth tile. Choose **Ramp** for a continuous slope. If placement fails, look for occupied cells or a low ceiling.

## Extend the landing

Switch to **Floor +1**. Use **Deck** to extend the landing sideways over the hall. Leave part of the room open so you can look down. Dim tiles show the adjacent level. Use **Opening** to remove an unoccupied section of deck.

Return to **Ground**, move the camera to the foot of the stairs, then walk up in **3D**. Check that you can also walk beneath the gallery. Drops block movement.

## Walls, fences and railings

Open **Floors → Edges**. To use a surface as a solid wall or a floor, choose **Wall** or **Floor**, select a tile from **Surfaces** and drag a rectangle. The Wall tool skips occupied cells. In ordinary Place mode, **Timber Frame** (`#252`) paints a wall.

For an edge, choose **N**, **E**, **S** or **W**. Pick **Railing**, **Fence** or **Low wall**, then drag across the plan. Only the chosen side of the rectangle gets a barrier. Characters cannot walk through it from either side. Paint from the other side to replace the same barrier. These tools skip walls and stair or ramp tiles.

**Open** removes the barrier and suppresses automatic rails. **Auto** follows the shape of the drop. Try the [seven-tile bridge](./authoring.md#bridge) to see why the ends stay open.

### Choose the posts and boards {#edge-tiles}

<Screenshot file="fencing.png" alt="A fence made with Dark Wood posts and Wood Slats boards. The Boards swatch is selected in Edges." />

1. Pick **Fence**. Click **Posts** in the right sidebar, then choose Dark Wood (`#211`) in **Tiles** on the left.
2. Click **Boards** and choose Wood Slats (`#207`). The two pictures show which tiles the brush will use. Press **/** to search by number. Press **/** again for a fresh search.
3. Choose a compass direction and drag in Plan. Paint over an existing stretch to change just that stretch. One undo reverses the stroke.

**Railing** and **Auto** each have their own post and board choices. To change the starter bridge, switch to Floor +1, choose **Auto** and paint along the exposed sides. The rail still disappears where the deck meets a bank. **Low wall** uses one **Wall tile**.

To match an existing fence, choose the compass direction, press **Sample** and click the tile bordering that side. Sampling copies the kind and both materials into the brush. You can sample from the opposite tile by reversing the direction. **Reset** restores the current brush’s original artwork. Repaint the edge to apply it.

Painted edges save with the map. The current brush choices are temporary. Picking a different post leaves earlier strokes alone.

## Build an arch or lintel {#openings}

Open **Crypt** in **Plan + 3D**. Click **Floors → Building** and select the door at (0, −4) in Plan. Try the **−** and **+** buttons under **Passage width**. The door changes from a single leaf to a pair as you widen the passage.

<Screenshot file="openings.png" alt="A three-tile arch in the Crypt with the opening shape and passage width controls visible in Building." />

To build your own passage, start with a level floor and room on either side.

1. Open **Floors → Building**. On maps with several storeys, click the current floor name in place of **Floors**. Select a wall, a bare floor tile or a door in Plan.
2. Choose **Arch** for a curved top or **Lintel** for a straight one. Cutting a wall leaves a floor under the opening. An indoor door set to **Auto** already has an arch. For a timber or outdoor stone entrance, use the **Entrance** arrows to switch to **Arch** or **Lintel**.
3. Set **Front faces** while the opening is one tile wide. Doors swing away from this side. A north or south facing opening widens east first, then west. An east or west facing opening widens south first, then north.
4. Increase **Passage width** to two or three tiles. The editor can cut through side walls and fill gaps in the floor. Clear any objects in the way first. Click any part of the opening to select it. Narrow it to one tile to rotate it.
5. Leave the passage open or place a tile from **Doors** on the original square. Both leaves share the same lock, events and map link.

Narrowing restores the side walls. **Remove frame** leaves the original square open and keeps any door and link there. To keep the arch and remove the door, use **Erase** once on the door. Use **Undo** to restore the original cut.

## Dress a doorway

Choose **Building** and click a door in Plan. Set the entrance type and facing. For a timber frontage, change the roof, windows and inn sign. The [tavern recipe](./authoring.md) shows the solid wall footprint and where the barrels go.

### Choose building materials {#building-materials}

With the door selected, open **Building → Materials…**. Pick a part on the right and click a tile on the left. The change appears immediately on that entrance. Try **Plan + 3D** so you can check the result from the road.

<Screenshot file="house-materials.png" alt="The inn with a brick gable, reinforced door, ivory windows and a green potion sign selected in Materials." />

| Part | Where it appears |
| --- | --- |
| Door | The actual door. Choose from **Doors** to keep the link, arrival and behavior. |
| Roof and Gable | Roof covering and the triangular end below a pitched roof. Walk around to see the roof surface. |
| Infill and Trim | Panel above the doorway, beams, frames and eaves. |
| Window, Panes and Sill | Window tile, four bright inserts and the ledge beneath. Switch **Panes off** if the artwork already contains its own glass. |
| Sign and Backing | Emblem and the board beneath it. Try Green Potion (`#427`) for an apothecary. |
| Stone and Arch | **Stone** covers the portal or wall above an opening. **Arch** supplies the blocks for both shapes. The default wall (`#171`) supplies several different stones. For a custom tile, draw a single block. |

If a part is hidden, use **Back** to check the entrance, roof, windows and inn sign. A flat roof hides the gable. To build a timber-style roof over other wall tiles, choose **Timber** for the entrance and keep the footprint solid. Use **Edges → Wall** to paint the outer walls themselves.

**Reset tile** restores the selected part. Click the highlighted part again to clear the selection and reveal **Reset all**. This restores that doorway’s decorative materials and pane setting. The door itself, the shape controls and the link stay in place. Use **Undo** to reverse a door swap.

Choosing a tile changes the assignment on this entrance. [Pasting artwork](./artwork.md) replaces the tile wherever the project uses it.

## Adjust headroom

One storey is three tiles high. **Raise** and **Lower** move the floor by a quarter tile. Indoor ceilings have separate controls. The editor rejects changes that leave less than 1.75 tiles of headroom.

Use **+ Above** and **+ Below** to add levels. For an entrance to a different map, [link the doors](./maps.md) instead.

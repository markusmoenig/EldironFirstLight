---
title: Building a gallery
sidebar_label: Floors and stairs
description: Place stairs, ramps and a deck above a room while keeping the floor below walkable.
---

Open **Tavern** in the bottom map strip. Use the right arrow to see more maps. Switch between **Ground** and **Floor +1** to see how the gallery overlaps the hall.

<Screenshot file="gallery.png" alt="Looking across the upper gallery in the tavern." />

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

**Open** removes the barrier and suppresses automatic rails. **Auto** restores the default for the drop. Try the [seven-tile bridge](./authoring.md#bridge) to see why the ends stay open.

## Dress a doorway

Choose **Building** and click a door in Plan. Set the entrance type and facing. For a timber frontage, change the roof, windows and inn sign. The [tavern recipe](./authoring.md) shows the solid wall footprint and where the barrels go.

## Adjust headroom

One storey is three tiles high. **Raise** and **Lower** move the floor by a quarter tile. Indoor ceilings have separate controls. The editor rejects changes that leave less than 1.75 tiles of headroom.

Use **+ Above** and **+ Below** to add levels. For an entrance to a different map, [link the doors](./maps.md) instead.

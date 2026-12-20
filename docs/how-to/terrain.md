---
title: Painting and sculpting terrain
sidebar_label: Terrain
description: Paint ground tiles, shape hills and carve a path with the Terrain brushes.
---

Try painting a sandy patch beside the road on **Overland**. Use **Plan + 3D** so you can watch the ground change from the hill as you paint on the inset map.

<Screenshot file="terrain-paint.png" alt="Paint tiles selected in Terrain, with sand and a two-tile radius beside the inset plan." />

## Paint a patch of sand

1. Choose **Ground** and open **Terrain** beside it. Terrain is available on outdoor maps.
2. Select **Paint tiles**, then **Sand**. For more ground tiles, open **Surfaces → More** in the left palette.
3. Set **Radius** to **1**. Click a grass tile next to the road. Check the result in 3D.
4. Increase the radius and drag along the road to widen the sandy patch. **Undo** removes that entire stroke. The first tile stays in place.

Painting changes the ground artwork. Heights, props and steep slope restrictions stay in place. Your chosen tile stays visible even on steep cliffs by default. Turn on **Auto rock on cliffs** before a stroke to let rock show on steep slopes. Your painted material returns if you smooth the slope. Repaint with the option off to keep a tile visible at any grade. Empty cells, walls, linked entrances and inclines are skipped. To extend the map into empty space, click **Done** and use a regular Surfaces brush.

## Set a precise elevation

Choose **Raise** to leave tile painting, then **Corner height**. Click a grid intersection in Plan. The gold square marks the selected corner. Click **Height**, enter a value from −64 to 64 in tiles and press **Enter**. Heights snap to sixteenths of a tile. Zero restores the original flat elevation.

Corner (X, Z) is the northwest corner of tile (X, Z). Up to four tiles share it. Shape a building pad before placing walls or linking doors. An empty or protected corner cannot be changed. For a ready-made valley on an empty map, open **Map → Manage → Build Overland valley**.

## Change the slope

Try **Raise** on the grass away from the road. Each stroke moves the terrain once. Release and drag again to build a taller hill. Contours are one tile apart in height and red shading marks slopes too steep to walk.

| Tool | What it does |
| --- | --- |
| Raise or Lower | Lifts or sinks the ground under the brush |
| Smooth | Averages nearby corners to soften bumps |
| Flatten | Takes the first point as the target height. Use full strength for a level patch |
| Cliff | Raises a sharp rock slope |
| Path | Paints dirt and smooths the route underneath |

**Radius** controls the footprint. **Strength** sets the amount per stroke. **Falloff** softens the edge. Walls, stairs, linked entrances and bridge landings constrain the shape of the ground.

## Test the route

Click **Done**, use the arrow beside **Play** to choose **From Here → Play in Editor** and walk your new route in both directions. If a rise blocks you, stop and use **Smooth** to spread the climb over more tiles. Beneath a bridge, leave enough space to [walk under the deck](./floors.md).

The starter channel is dry. Water depth and swimming are planned.

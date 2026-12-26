---
title: Terrain and water
sidebar_label: Terrain
description: Paint paths, sculpt hills, level a pad and fill a pond or river with water. Check bridge clearance, reflections and wading depth.
---

Try painting a sandy patch beside the road on **Overland**. Use **Plan + 3D** so you can watch the ground change from the hill as you paint on the inset map.

<Screenshot file="terrain-paint.png" alt="Paint selected in Terrain, with sand and a two-tile radius beside the inset plan." />

## Paint a patch of sand

1. Click **Terrain** beside **Build**. Terrain is available on the ground floor of outdoor maps.
2. Select **Paint**, then **Sand**. For more ground tiles, open **Surfaces → More** in the left palette.
3. Set **Radius** to **1**. Click a grass tile next to the road. Check the result in 3D.
4. Increase the radius and drag along the road to widen the sandy patch. **Undo** removes that entire stroke. The first tile stays in place.

Painting changes the ground artwork. Heights, props and steep slope restrictions stay in place. Your chosen tile stays visible even on steep cliffs by default. Turn on **Auto rock on cliffs** before a stroke to let rock show on steep slopes. Your painted material returns if you smooth the slope. Repaint with the option off to keep a tile visible at any grade. Empty cells, walls, linked entrances and inclines are skipped. To extend the map into empty space, click **Done** and use a regular Surfaces brush.

## See where tiles meet {#joins}

Follow the dirt path to the bridge in **Overland**. In **Plan**, each square shows the tile you painted. Switch to **3D** or **Play** and look down where the path meets the planks. A few pixels of dirt and moss spill onto the deck. The same pattern stays in place in first person, 2.5D top down and isometric.

<Screenshot file="terrain-joins.png" alt="Looking down from the timber bridge toward the south bank. Dirt and moss break up the straight edge of the first planks." />

For a continuous dirt path, use **Clay Fine** (`#67`). **Clay Rough** (`#66`) has a dark stripe on its west edge.

Try painting sand next to cobbles or moss beside rough stone. The edges form automatically on outdoor ground. Walls, fences, steps and house floors keep their edges. A bridge drawn with [Build → Bridges](./floors.md#edit-bridge) picks up the bank texture at each end when the deck is level with the land. Raising or lowering the deck leaves a visible step.

Only the artwork changes. Use **Smooth** to change the slope or **Level pad** to flatten a site.

## Level a building site {#pad}

On **Ground** of an outdoor map, choose **Terrain → Sculpt → Level pad**. Drag a rectangle over existing ground. The first tile sets the height, or click **Enter height…** and type a value from −64 to 64. **Use first tile height** returns to sampling. The site snaps to sixteenths of a tile.

<Screenshot file="level-pad.png" alt="The rectangular pad preview shows a six by five site at height 1.50 and two tiles of blending around it." />

**Blend** softens up to eight rows of corners around the site. Zero leaves the neighbouring corners alone. The edge of the pad still shares corners with the next tile. Watch the contours and steep slopes, especially along the approach. Use **Plan + 3D** to see the proposed slope while dragging. Release in Plan to apply it in one undo step. A red rectangle means the edit cannot be applied. Check the message above the plan.

Walls, framed passages, house foundations, bridge landings, inclines and linked entrances protect their corners. Use [Build → Houses](./floors.md#houses) to draw a house directly with the same height and blending settings. For a meandering path, use **Flatten** or **Smooth** instead.

## Set a precise elevation

Choose **Raise** to leave tile painting, then **Corner height**. Click a grid intersection in Plan. The gold square marks the selected corner. Click **Height**, enter a value from −64 to 64 in tiles and press **Enter**. Heights snap to sixteenths of a tile. Zero restores the original flat elevation.

Corner (X, Z) is the northwest corner of tile (X, Z). Up to four tiles share it. Shape a building pad before placing walls or linking doors. An empty or protected corner cannot be changed. For a ready-made valley on an empty map, open **Map → Manage → Build Overland valley**.

## Change the slope

Try **Raise** on the grass away from the road. Each stroke moves the terrain once. Smooth and Path ignore missing terrain at the map edge. Release and drag again to build a taller hill. Contours are one tile apart in height and red shading marks slopes too steep to walk.

| Tool | What it does |
| --- | --- |
| Raise or Lower | Lifts or sinks the ground under the brush |
| Smooth | Averages nearby corners to soften bumps |
| Flatten | Takes the first point as the target height. Use full strength for a level patch |
| Cliff | Raises a sharp rock slope |
| Path | Paints Clay Fine and smooths the route underneath |

**Radius** controls the footprint. **Strength** sets the amount per stroke. **Falloff** softens the edge. Walls, stairs, linked entrances and bridge landings constrain the shape of the ground.

## Test the route

Click **Done**, use the arrow beside **Play** to choose **From Here → Play in Editor** and walk your new route in both directions. If a rise blocks you, stop and use **Smooth** to spread the climb over more tiles. Beneath a bridge, leave enough space to [walk under the deck](./floors.md).

## Fill a basin {#water}

[Compare the dry canyon and the river](/#comparisons) before you try it in the editor.

On **Overland**, choose **Plan + 3D → Terrain → Water**. Click the river beside the bridge in Plan. Try **−** and **+** to shift the shoreline by a quarter tile, or click **Level** and enter an exact height. Watch the water rise against the banks in 3D.

<Screenshot file="water-tool.png" alt="The selected canyon in Plan and 3D. Water is at level 2.25 with half a tile of space under the bridge." />

**Level** measures height from the map’s zero point. **Depth** measures the water above the lowest corner of the source tile. The bridge readout shows the smallest gap under the deck. The starter river reaches the edges of the map on purpose. If you see **Reaches an open edge** while making a pond, lower the level or raise the banks before applying.

- To make a pond, use **Sculpt → Lower** to dig a hollow. Switch to **Water** and click a low tile. The preview spreads across connected ground up to the chosen height.
- Choose **Apply** to save the fill in one edit. **Cancel** or **Esc** discards the preview. Later terrain edits reshape the shoreline around the same source.
- To drain the basin, select the water and choose **Remove water**. The bed keeps its height and painted tiles.

### Cross at dusk

Set **Time** to **18:00**, press **Play** and look down from the starting hill as the clock reaches **18:12**. The bridge torches cast broken trails of light on the ripples. The starter level of **2.25** makes the middle of the canyon too deep to cross on foot. Use the bridge.

<Screenshot file="valley-torchlight.png" alt="From the starting hill at dusk, golden reflections flank the timber bridge leading to the Crypt and tavern." />

To try wading, set the river level to **0.75** and apply it. Place the camera on Ground at **(−4, 7)** and look east. You can walk slowly through up to three quarters of a tile of water. Deeper water blocks movement.

<Screenshot file="under-bridge.png" alt="Looking east under the bridge after lowering the water to wading depth." />

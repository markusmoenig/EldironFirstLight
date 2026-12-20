---
title: Torchlight and time of day
sidebar_label: Light and time
description: Adjust individual lights, fog, outdoor daylight and the shared world clock.
---

On **Overland**, switch to **3D**. Drag **Time** beside Play to **18:00**. Watch the hills darken around the fires by the bridge.

<Screenshot file="overland-dusk.png" alt="The starter valley at dusk with lit torches leading down the road." />

## Set the clock

The toolbar previews daylight and sets the project start time in five-minute steps. In **Map**, click the clock rate below the project style to cycle through normal, fast, paused and slow. Pause the clock to compare lighting at the same hour.

One clock runs across maps. Go inside, spend some time in the tavern and walk back out to see the effect.

## Mount a torch

Choose **Tiles** and search for `#294`. Click a wall to place the torch on its exposed side nearest the camera. Its symbol appears on the adjacent floor tile. Select that symbol to adjust or erase the torch. A chest, character or door in that spot blocks placement. At an automatic room boundary, click the last floor tile inside the room.

## Light the Crypt

1. Select **Crypt** in the map strip and switch to **Plan + 3D**.
2. Use **Select** to pick a torch. Reduce its intensity to zero. The flame stays visible while the warm reflection disappears from the floor.
3. Bring the intensity back up. Increase the radius to reach the far wall, then try a cooler color with the swatch.

Click a number beside **Radius** or **Intensity** to type an exact value. Radius runs from 1 to 10 tiles. Intensity runs from 0 to 2. The Cellar torches use 7 and 1.45.

The change belongs to the selected light. Solid walls and closed doors block direct light. The renderer uses the nearest 16 active lights within range.

## Change the air

Open **Style → Atmosphere** to adjust the fog. Hold **Compare** to check the silhouette through the arch. [Duplicate the style](./styles.md) first if other maps should keep their current lighting.

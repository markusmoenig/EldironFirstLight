---
title: Torchlight and time of day
sidebar_label: Light and time
description: Set the time of day, adjust torchlight and fog, and see reflections on water.
---

On **Overland**, switch to **3D**. Drag **Time** beside Play to **18:00**. Watch the hills darken around the fires by the bridge.

<Screenshot file="overland-dusk.png" alt="The starter valley at dusk with lit torches leading down the road." />

For the [homepage view](/), start a new **Starter World** and set **Time** to **18:00**. Press **Play** and wait until the clock reads **18:12**. The torches reflect on both sides of the bridge. [Change the river level](./terrain.md#water) to move the shoreline.

## Set the clock

The toolbar previews daylight and sets the project start time in five-minute steps. In **Map**, click the clock rate below the project style to cycle through normal, fast, paused and slow. Pause the clock to compare lighting at the same hour.

One clock runs across maps. Go inside, spend some time in the tavern and walk back out to see the effect.

## Mount a torch

Choose **Tiles** and search for `#294`. Click a wall to place the torch on its exposed side nearest the camera. Its symbol appears on the adjacent floor tile. Select that symbol to adjust or erase the torch. A chest, character or door in that spot blocks placement. At an automatic room boundary, click the last floor tile inside the room.

With [3D Objects](./artwork.md#static-props), the torch shaft and basket stay fixed as you walk past. The flame animates separately. We placed both sizes of rock beside the bridge torch for this comparison.

<Screenshot file="torch-3d.png" alt="A torch standing between two rocks at the bridge, with firelight reflected in the water." />

<details>
<summary>Compare the same view with Billboards</summary>

<Screenshot file="torch-billboards.png" alt="The same rocks and torch as flat sprites by the bridge." />

</details>

Braziers and fireplaces also have solid frames. [Rotate a fireplace](./artwork.md#rotate-prop) to aim its opening into the room. The fire turns with it.

<Screenshot file="hearth-3d.png" alt="Light spills from the recessed firebox onto the Tavern floor beside a barrel." />

<details>
<summary>See the Tavern fireplace with Billboards</summary>

<Screenshot file="hearth-billboards.png" alt="The same fireplace and barrel as flat sprites in the Tavern." />

</details>

## Light the Crypt

1. Select **Crypt** in the map strip and switch to **Plan + 3D**.
2. Use **Select** to pick a torch. Reduce its intensity to zero. The flame stays visible while the warm reflection disappears from the floor.
3. Bring the intensity back up. Increase the radius to reach the far wall, then try a cooler color with the swatch.

Click a number beside **Radius** or **Intensity** to type an exact value. Radius runs from 1 to 10 tiles. Intensity runs from 0 to 2. The Cellar torches use 7 and 1.45.

The change belongs to the selected light. Solid walls and closed doors block direct light. The renderer uses the nearest 16 active lights within range.

## Change the air

Open **Style → Atmosphere** to adjust the fog. Hold **Compare** to check the silhouette through the arch. [Duplicate the style](./styles.md) first if other maps should keep their current lighting.

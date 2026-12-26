---
title: Maps and travel
description: Set indoor and outdoor environments, link doors, choose arrivals and preview map transitions.
---

Select a map in the bottom strip. Click its card again or click **Map** at the bottom right to open the inspector. Click the name to rename the map.

<Screenshot file="map-settings.png" alt="The Overland map with its environment, style and transition controls." />

Choose **Interior** for a ceiling and boundary walls. **Ceilings** beside the map name sets the default tile, height, beams and openings. Use [Build → Ceilings](./floors.md#ceilings) to override individual rooms. **Outdoors** gives you open sky, [daylight](./lighting.md) and [terrain brushes](./terrain.md). On Ground you can [fill a basin with water](./terrain.md#water) or use [Build](./floors.md) to draw houses and bridges.

Open **Map → View…** to choose **First person**, **2.5D top down** or **Isometric** as the [project perspective](./perspective.md) or as an override under **This map**. Choose **Inherit** to follow the project again. The camera setting is independent of the map’s style and entry transition.

## Manage the map strip

Open **Map → Manage**. Add an empty map or move the current map left or right. The first map opens when you load the project. **Play → From Start** also starts there, at its saved arrival. Choose **From Here** with the arrow beside **Play** to test at the editor camera. Moving or renaming a map preserves its links. **Delete map** asks for confirmation. Keep at least one map. Remove incoming door links, named locations and Travel references first. **Undo** can restore a deleted map.

On a fresh empty map, **Build Overland valley** creates the [starter landscape](./authoring.md) with three local doors. The existing map name and visual settings carry over, and the environment switches to Outdoors. To start a whole new file with one empty map, use **New blank project**.

## Connect two doors

Try this on a copy of your project with two maps and a door on each.

1. On the destination map, place the camera one step inside the entrance. Face into the room. With no door selected, open **Map** and click **Set arrival at camera**. This saves the floor and rounds the facing to the nearest cardinal direction.
2. Return to the source map, select its door and set **Selected door leads to** to the destination.
3. Choose **Use door to enter** to require an action, as at the Crypt, or **Walk in or use door** for automatic entry, as at the Tavern.
4. Repeat in the other direction to add a return trip. Test both directions in **Play**.

Choose **Local door** to remove a link. A local door opens within the room. Linking a door clears its local behavior. Changing the destination resets that door to manual entry at the new map’s arrival.

## Return by a different route

<Screenshot file="door-landing.png" alt="The Crypt exit returns to Overland at X 0, Z −4, facing south." />

1. On the destination map, drag the camera to a walkable tile. Face the way the player should look. With no door selected, click **Map → Mark door landing**.
2. On the source map, select the linked door. Open **Map → Map arrival… → Use marked landing**. The mark is temporary. The applied landing belongs to that door and saves with the project.
3. To adjust it, click **Custom landing…**. Type X and Z or use the arrows. Cycle the floor and facing. **Use map arrival** restores the shared destination.

Test in Play. A blocked arrival can move the player to the nearest walkable tile. If the floor has none, the trip fails.

## Give the destination its own look

Set **Map style** to a [custom style](./styles.md) or choose **Inherit** to follow the project style shown beside **World**. Duplicating a shared style lets you change one map independently.

Under **On entry**, select **Instant**, **Fade** or **Blend**. Set the duration for a fade or blend between 0.1 and 5 seconds. Fade also lets you choose a color. Switch maps and use **Replay** to see the transition from the previous map without starting Play.

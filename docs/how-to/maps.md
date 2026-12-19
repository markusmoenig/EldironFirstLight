---
title: Maps and travel
description: Set indoor and outdoor environments, link doors, choose arrivals and preview map transitions.
---

Select a map in the bottom strip. Click its card again or click **Map** at the bottom right to open the inspector. Click the name to rename the map.

<Screenshot file="map-settings.png" alt="The Overland map with its environment, style and transition controls." />

Choose **Interior** for a ceiling and boundary walls. **Outdoors** gives you open sky, [daylight](./lighting.md) and [terrain brushes](./terrain.md).

## Connect two doors

Try this on a copy of your project with two maps and a door on each.

1. On the destination map, place the camera one step inside the entrance. Face into the room. With no door selected, open **Map** and click **Set arrival at camera**. This saves the floor and rounds the facing to the nearest cardinal direction.
2. Return to the source map, select its door and set **Selected door leads to** to the destination.
3. Choose **Use door to enter** to require an action, as at the Crypt, or **Walk in or use door** for automatic entry, as at the Tavern.
4. Repeat in the other direction to add a return trip. Test both directions in **Play**.

Choose **Local door** to remove a link. A local door opens within the room.

## Give the destination its own look

Set **Map style** to a [custom style](./styles.md) or choose **Inherit** to follow **Project style**. Duplicating a shared style lets you change one map independently.

Under **On entry**, select **Instant**, **Fade** or **Blend**. Set the duration for a fade or blend between 0.1 and 5 seconds. Fade also lets you choose a color. Switch maps and use **Replay** to see the transition from the previous map without starting Play.

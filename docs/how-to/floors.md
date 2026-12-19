---
title: Building a gallery
sidebar_label: Floors and stairs
description: Build a gallery and customize roof, window, sign, wall, fence post, board and railing tiles.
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

**Open** removes the barrier and suppresses automatic rails. **Auto** follows the shape of the drop. Try the [seven-tile bridge](./authoring.md#bridge) to see why the ends stay open.

### Choose the posts and boards {#edge-tiles}

<Screenshot file="fencing.png" alt="A fence made with Dark Wood posts and Wood Slats boards. The Boards swatch is selected in Edges." />

1. Pick **Fence**. Click **Posts** in the right sidebar, then choose Dark Wood (`#211`) in **Tiles** on the left.
2. Click **Boards** and choose Wood Slats (`#207`). The two pictures show which tiles the brush will use. Press **/** to search by number. Clear the old query before searching again.
3. Choose a compass direction and drag in Plan. Paint over an existing stretch to change just that stretch. One undo reverses the stroke.

**Railing** and **Auto** each have their own post and board choices. To change the starter bridge, switch to Floor +1, choose **Auto** and paint along the exposed sides. The rail still disappears where the deck meets a bank. **Low wall** uses one **Wall tile**.

To match an existing fence, choose the compass direction, press **Sample** and click the tile bordering that side. Sampling copies the kind and both materials into the brush. You can sample from the opposite tile by reversing the direction. **Reset** restores the current brush’s original artwork. Repaint the edge to apply it.

Painted edges save with the map. The current brush choices are temporary. Picking a different post leaves earlier strokes alone.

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
| Stone and Arch | Outdoor stone portal and indoor arch backing, then the individual indoor arch blocks. |

If a part is hidden, use **Back** to check the entrance, roof, windows and inn sign. A flat roof hides the gable. To build a timber-style roof over other wall tiles, choose **Timber** for the entrance and keep the footprint solid. Use **Edges → Wall** to paint the outer walls themselves.

**Reset tile** restores the selected part. Click the highlighted part again to clear the selection and reveal **Reset all**. This restores that doorway’s decorative materials and pane setting. The door itself, the shape controls and the link stay in place. Use **Undo** to reverse a door swap.

Choosing a tile changes the assignment on this entrance. [Pasting artwork](./artwork.md) replaces the tile wherever the project uses it.

## Adjust headroom

One storey is three tiles high. **Raise** and **Lower** move the floor by a quarter tile. Indoor ceilings have separate controls. The editor rejects changes that leave less than 1.75 tiles of headroom.

Use **+ Above** and **+ Below** to add levels. For an entrance to a different map, [link the doors](./maps.md) instead.

---
title: Replacing artwork
description: Choose 3D Objects or Billboards, rotate props, edit character poses and sprite sheets, set hand positions and replace tiles.
---

## Choose an art set

Open **Style → Artwork**. **First Light** uses 32 × 32 tiles, taller doors, 32 × 64 character frames and individual icons for the starter items and spells. **Classic** uses the original sheets with 16-pixel cells. Hold **Compare** to see the saved look. **Apply** changes the art across every map in the project. **Cancel** returns to your previous set.

The two views below use the same camera and lighting. The knight, cask and chest keep their positions and rules when the art changes.

<Screenshot file="art-first-light.png" alt="The Crypt knight between an iron-bound cask and a chest in First Light artwork." />

<details>
<summary>See the same room with Classic artwork</summary>

<Screenshot file="art-classic.png" alt="The same knight, cask and chest in the original 16-pixel artwork." />

</details>

Both sets work with all five [rendering styles](./styles.md). For example, try the Classic artwork with Storybook lighting. The Classic rendering style changes the way the scene is shaded. It leaves your artwork choice alone.

## Give props depth {#static-props}

Open **Style → Artwork** and choose **3D Objects** or **Billboards** just below the art set. The choice applies to every map and works with both First Light and Classic artwork.

<Screenshot file="props-setting.png" alt="The Artwork panel with 3D Objects selected beside Billboards, above the palette and color controls." />

**3D Objects** is the default. Walk around a standing cask to see its hoops and lid. A gravestone has a stepped crown, a narrow edge and a plain stone back. You can try this in Overland at the graves on the way to the Crypt.

<Screenshot file="props-3d.png" alt="A gravestone, a barrel lying on its side and a standing cask in the Crypt. The camera looks down on their upper surfaces." />

Choose **Billboards** to see the same props turn toward the camera as you walk. Hold **Compare** to check the saved setting, then choose **Apply** to keep the change or **Cancel** to discard it.

<Screenshot file="props-billboards.png" alt="From the same camera, the three flat sprites face the viewer." />

[Switch between both views on the homepage](/#comparisons) to see the chest, sack and bookcase from a fixed angle.

The comparison above groups **Gravestone** (`#312`), **Barrel** (`#469`) and **Cask Standing** (`#708`) in the Crypt. All the starter world's **Props**, both sizes of rock and the [light fixtures](./lighting.md#mount-a-torch) have 3D shapes. Characters and vegetation keep their sprite artwork. Switching modes preserves placement, blocking and events.

### Rotate a prop {#rotate-prop}

1. With **3D Objects** active, open **Crypt** in **Plan + 3D**. Choose **Select** and click the chair at (10, −1).
2. Click **‹ 90°** or **90° ›** at the top of the inspector. The chair turns in place. The compass label and the gold arrow in Plan show which way it faces.
3. Turn the chair back to **North** to face the table. **Undo** reverses one turn at a time.

<Screenshot file="rotate-prop.png" alt="A selected chair faces north toward the table. The Plan arrow points up and the inspector shows North between the two rotation buttons." />

Each placement remembers its direction when you move it, save the project or switch temporarily to Billboards. Rocks, upright torches and braziers have no facing controls.

<Screenshot file="study-3d.png" alt="The chair back, table legs and bookcase seen from an angle in the Crypt." />

<details>
<summary>See the same room with Billboards</summary>

<Screenshot file="study-billboards.png" alt="The table, chair and bookcase facing the viewer from the same camera position." />

</details>

For a close look at the shapes, we grouped a bookcase, chest and sack together in a copy of the Crypt.

<Screenshot file="treasury-3d.png" alt="The side of a bookcase, rounded chest lid and tied sack in torchlight." />

<details>
<summary>Compare the three items with Billboards</summary>

<Screenshot file="treasury-billboards.png" alt="The same bookcase, chest and sack as flat sprites." />

</details>

## Change tile blocking

Tables, bookshelves, seats, barrels, casks, chests, gravestones, altars and fireplaces block movement by default. You can walk through small rocks, torches, braziers, signposts and sacks on otherwise clear ground.

Each blocking prop occupies one tile. Turning it or switching between **3D Objects** and **Billboards** keeps that footprint.

To make a table passable, open **Tiles**, press **/** and search for `#475`. Choose **Table**. Beside **All maps**, click **Blocking** to switch to **Non-blocking**. Try walking through the table in the Crypt, then stop Play and undo the change.

<Screenshot file="tile-blocking.png" alt="The Table brush selected in Tiles, with Blocking enabled beside All maps and the table visible in the Crypt." />

The setting applies to existing and future uses of that brush across the project. Switching art sets or replacing the artwork preserves it. For one particular table, use **Set blocking** in its [event graph](./behavior.md) and choose **Tile default** when the exception should end.

A blocked floor still stops you under a non-blocking object. Walls, gates and closed doors keep their own rules.

## Humanoid portraits and sprites

Open the [Character Creator](./libraries.md#character-creator) to change one actor’s look. The 32 × 32 portrait and 32 × 64 game figure use the same face, hair, colors and equipment choices. The portrait has its own pixel details around the eyes, hair and shoulders. It appears in the Actors library, [dialogue](./behavior.md#dialogue-portraits) and [shops](./libraries.md#try-the-innkeepers-graph).

Use **Actors → Rig → Sprite** for a complete custom drawing. Editing that shared brush changes the sprite and Classic fallback. A humanoid uses its own drawn body and the [shared hand positions](#place-the-hands).

## Preview character poses

In the Crypt, choose **Select** and click the skeleton beyond the arch. Expand **Artwork**. The **Faces** arrows turn this particular skeleton on the map. Set it to **North**, close Artwork and walk up behind it from the south. You should see its spine.

The arrows below **Faces** let you inspect one drawing, such as **Front right**, without turning the actor. Pick **Walk** or **Attack** to watch that angle in motion. **Fall** holds the last pose. Select the clip again to restart it.

<Screenshot file="actor-directions.png" alt="The Warden faces south in the Crypt while the Artwork panel previews its front-right pose." />

You can also start in **Actors → Art → Directions & frames**. This opens the shared brush in **Tiles**. All actors using it share the drawings and grip positions. Each placement keeps its own facing.

## Choose the number of views

The original Sword Fighter, Skeleton and Innkeeper brushes below use eight views. Each row shows the same pose from the front, around the right side, across the back and around the left side.

<Screenshot file="character-turns.png" alt="Eight views each of the sword fighter, skeleton and innkeeper, including side and rear poses." />

| Setting | Rows in a copied sheet, from top to bottom |
| --- | --- |
| **Single** | Front |
| **4 views** | Front, right, back, left |
| **8 views** | Front, front right, right, back right, back, back left, left, front left |

First Light supplies eight angles for all 87 character, monster and animal brushes. Classic starts with one. Reducing the number hides unused rows. Switch back to see your edits again.

On characters with named clips, **Idle**, **Walk**, **Attack**, **Cast**, **Hurt** and **Fall** reuse poses. Editing a shared frame updates every clip that uses it. Shorter sets have individual thumbnails. Keep the transparent space above a small creature so its feet stay on the floor.

## Edit a single frame

1. For a character, choose **Frame** and the angle you want to change. Click the large preview to pause it or choose a frame thumbnail.
2. Click **Copy**. The editor freezes the displayed frame and copies its source pixels.
3. Edit the image in a pixel editor. Keep its dimensions and copy the result back to the clipboard.
4. Click **Paste**. Restart the preview and watch the frame in motion.

On Linux, First Light supports clipboard images and text on X11 and on Wayland desktops with the data-control protocol. If your compositor lacks that protocol, you can use XWayland.

The replacement affects that brush and frame everywhere in this project. **Undo** restores the previous version. Save the project to keep the edit. The original PNG files stay untouched. When you switch sets, First Light fits your replacement to the new frame for display. Switch back and the original pasted pixels are still there.

For a color change across all frames, try an [Artwork color rule](./styles.md#choose-where-to-apply-color).

## Copy a character sheet

Choose **Sheet** and click **Copy**. Each column is one source frame. The skeleton has twelve columns of 32 × 64 pixels. With four views the sheet measures 384 × 256 pixels. Eight views need 384 × 512. The inspector shows the dimensions for the current brush.

Edit the copied sheet and paste it back with **Sheet** selected. One **Undo** restores all the rows together. To use one still image for every action, choose **Single → Sheet** and paste one 32 × 64 frame. **Frame → Reset pose** restores the built-in drawing for the selected angle and pose.

## Place the hands

Choose a frame, open **Grips** and choose **Main** or **Off**. Click the hand in the large preview to set the grip. The gold marker shows the selected hand. The small line shows the angle. Use the arrows to rotate it in 15° steps and click **Front** or **Behind** to choose the drawing order. **Reset** restores both grips for that pose and angle.

<Screenshot file="actor-grips.png" alt="Hand markers on a skeleton with controls for the main hand, off hand, drawing order and angle." />

Grips are saved in the project. A copied image carries only pixels. For a [rigged humanoid](./libraries.md#equip-a-humanoid), open **Actors → Rig → Grips** to see the equipped items while you work. All humanoids use the grips on **Sword Fighter #783**. A complete sprite keeps any weapon painted into its artwork.

## Replace a building tile

With a part highlighted in [Doors & arches → Materials](./floors.md#building-materials) or [Walls & fences](./floors.md#edge-tiles), **Edit → Copy Artwork** copies that tile’s first frame. Pasting changes that frame everywhere the tile appears in this project. To change only the selected house or fence run, choose a different tile from the palette instead.

## Check the result in Play

In [2.5D or isometric view](./perspective.md), turn and walk to see the Traveller from different angles. In first person, walk around a guard to check its sides and back. In combat, watch the target react to a hit and turn to retaliate. A wall torch loops four flame frames independently of its [light settings](./lighting.md). You can change its drawing without changing how far it lights the room.

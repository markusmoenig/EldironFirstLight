---
title: Replacing artwork
description: Copy and paste a tile or animation frame, preview skeleton poses and edit a torch.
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

## Change tile blocking

In **Tiles**, press **/** and search for `#712`. Choose **Chest**. The inspector shows its role, `Props.Chest`, and the **All maps** button shows **Blocking**. Click once to make it **Non-blocking**. Walk through a chest in Play, then stop and undo the change.

<Screenshot file="tile-blocking.png" alt="The Chest brush selected in Tiles, with the All maps blocking button above its role and artwork." />

This setting applies to existing and future uses of that brush as a floor or object in this project. It survives a switch between Classic and First Light. Copying artwork onto a different brush leaves that brush’s own rules in place.

A blocked floor still stops you under a non-blocking object. Walls, gates and closed doors keep their own rules. For one particular chest, use **Set blocking** in its [event graph](./behavior.md) and choose **Tile default** when the exception should end.

## Preview character poses

Select a skeleton in **Plan** or **3D**. In **Artwork**, choose **Idle**, **Walk**, **Attack** or **Fall** to see the clip. Fall holds its last pose. Select the clip again to restart it.

<Screenshot file="skeleton.png" alt="A skeleton selected in the Crypt with its animation frames in the inspector." />

The First Light humanoids with twelve poses also have these four clips. The sixteen-pose characters add **Cast**. Smaller sets have individual thumbnails. The full frame includes the space above a small creature so its feet line up with the floor.

## Edit a single frame

1. Click the large preview to pause it or choose a frame thumbnail.
2. Click **Copy**. The editor freezes the displayed frame and copies its source pixels.
3. Edit the image in a pixel editor. Keep its dimensions and copy the result back to the clipboard.
4. Click **Paste**. Restart the preview and watch the frame in motion.

On Linux, First Light supports clipboard images and text on X11 and on Wayland desktops with the data-control protocol. If your compositor lacks that protocol, you can use XWayland.

The replacement affects that brush and frame everywhere in this project. **Undo** restores the previous version. Save the project to keep the edit. The original PNG files stay untouched. When you switch sets, First Light fits your replacement to the new frame for display. Switch back and the original pasted pixels are still there.

For a color change across all frames, try an [Artwork color rule](./styles.md#choose-where-to-apply-color).

## Replace a building tile

With a part highlighted in [Building → Materials](./floors.md#building-materials) or [Edges](./floors.md#edge-tiles), **Edit → Copy Artwork** copies that tile’s first frame. Pasting changes that frame everywhere the tile appears in this project. To change only the selected house or fence run, choose a different tile from the palette instead.

## Check the result in Play

Play shows the idle cycle for characters with named clips in First Light. The other poses are previews in the editor. A wall torch loops four flame frames independently of its [light settings](./lighting.md). You can change its drawing without changing how far it lights the room.

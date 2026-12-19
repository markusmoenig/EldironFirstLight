---
title: Replacing artwork
description: Copy and paste a tile or animation frame, preview skeleton poses and edit a torch.
---

Select a skeleton in **Plan** or **3D**. In **Artwork**, choose **Idle**, **Walk**, **Attack** or **Fall** to see the clip. Fall holds its last pose. Select the clip again to restart it.

<Screenshot file="skeleton.png" alt="A skeleton selected in the Crypt with its animation frames in the inspector." />

## Edit a single frame

1. Click the large preview to pause it or choose a frame thumbnail.
2. Click **Copy**. The editor freezes the displayed frame and copies its source pixels.
3. Edit the image in a pixel editor. Keep its dimensions and copy the result back to the clipboard.
4. Click **Paste**. Restart the preview and watch the frame in motion.

The replacement affects that brush and frame everywhere in this project. **Undo** restores the previous version. Save the project to keep the edit. The original PNG files stay untouched.

For a color change across all frames, try an [Artwork color rule](./styles.md#choose-where-to-apply-color).

## Check the result in Play

Play shows the idle skeleton. The other poses are previews in the editor. A wall torch loops four flame frames independently of its [light settings](./lighting.md). You can change its drawing without changing how far it lights the room.

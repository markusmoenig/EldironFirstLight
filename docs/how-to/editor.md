---
title: Working in the editor
description: Switch between Plan and 3D, navigate with the keyboard or trackpad, find brushes and save projects.
---

Use **Plan** for the layout, **3D** for the [three camera previews](./perspective.md#preview-the-scene) and **Plan + 3D** to keep both on screen. **Tab** switches between Plan and 3D. Find the editing tools at the lower left. The camera icons at the upper left of the scene switch between first person, 2.5D top down and isometric.

In **Plan + 3D**, drag the diagonal arrow at the upper right of the plan. Drag up to make it taller, right to make it wider, or diagonally to change both. The lower-left corner stays put. First Light remembers the size when you switch views during the session.

<Screenshot file="mixed.png" alt="Plan + 3D with the Crypt plan over the first-person view, brushes on the left and the light inspector on the right." />

## Move around the map

In Plan, choose **Select** and drag the mint-green player marker to a walkable tile. Switch to **3D** to see the room from that spot. The marker is also available in the inset plan.

| Action | Controls |
| --- | --- |
| Pan the plan | Slide two fingers, right-drag or use WASD in Plan |
| Zoom at the pointer | Pinch, scroll the wheel or use ⌘-scroll on Mac |
| Recenter the plan | **Fit** or **F** in Plan |
| Walk and turn in 3D | **W/S** to walk, **A/D** to turn, **Q/E** to sidestep |
| Zoom the isometric or top-down view | Scroll or pinch over the scene |
| Use a nearby door, chest or character | **F** or tap the prompt in Play |
| Cast the first known spell | **H** or tap the spell in Play |
| Inventory, craft, spellbook and journal in Play | **I**, **C**, **B** and **V** |
| Cycle targets, cast or cancel while aiming | **Left / Right**, **Enter**, **Escape** |
| Cast a pinned spell | **1–8** |
| Save or restore a desktop checkpoint | **K** saves and **U** restores |
| Attack a nearby actor | **X** or tap **Attack** |

Use **Tiles**, **Actors**, **Items** and **Spells** at the top of the left sidebar. Click an [actor or item](./libraries.md) to edit the definition and enter Place mode. Click an empty floor tile to place it or drag the row onto the plan. Press **V** and click a placed character to see its [events](./behavior.md) on the right.

In **Plan + 3D**, open [Terrain](./terrain.md) on outdoor Ground to sculpt, paint and add water. Use [Build](./floors.md) for houses, bridges and floors. On maps with multiple floors, the floor selector stays available when you close Build.

Use **Select** (**V**) on a chair or chest to [turn just that prop](./artwork.md#rotate-prop). The arrows appear when **Style → Artwork → 3D Objects** is active.

## Work with brushes

Choose **Tiles**. Open **More** beside a category for the full set. Press **/** to search by name, role or ID such as `#43`. Select a brush, then click or drag on the plan. One undo reverses one stroke.

Choose a tile in the library to [change whether it blocks movement](./artwork.md#change-tile-blocking) on every map. Select a placement on the plan to edit its events.

The tools run from left to right in this order.

- **Place** (**B**) uses the current brush, actor or item.
- **Erase** (**E** in Plan) removes the top layer. Choosing another tile brush keeps Erase active.
- **Pick** (**I**) finds a tile in the palette or an item in its library and switches back to Place.
- **Room** (**R**) draws a rectangular room on the plan. Interior maps add walls around the floor.
- **Select** (**V**) opens the inspector for a placement. Drag a prop, actor or item on the plan to move it to an empty floor tile.

For a wide patch of ground, use the [terrain brush](./terrain.md).

## Choose a starting point

**New Project** lets you choose **Starter World** or **Blank Project**. **New Blank Project** skips the chooser. Draw a room with **R** or open **Map → Manage** to [build the starter valley](./authoring.md). **+ Map** adds a map to this project.

Move the green marker to the starting tile and choose **Map → Set arrival at camera**. The first map in the strip and its arrival determine where a new game begins. Moving the camera later leaves that arrival alone.

## Test your adventure

| Mode | Shortcut | What you see |
| --- | --- | --- |
| Play in Editor | **Enter** or **Play** | The game between a small plan and the test controls |
| Full Screen Play | **Shift+Enter** | The game fills the app window |

Use the arrow beside **Play** to choose either mode **From Start** or **From Here**. From Here uses the current map, floor, camera position and facing. Both start a fresh character. To keep your inventory and switch views during a test, press **Shift+Enter** while exploring.

<Screenshot file="brass-editor.png" alt="Play in Editor with a plan and brush palette at the left, game view in the middle and test controls on the right." />

In the editor test, click a torch on the small plan to change its intensity. Pick a brush to try a different floor, or choose **Select instead** to inspect again. Select a character to open an event graph. **Follow player** returns to the interaction in front of you. The hour buttons change the test clock.

**Stop** restores the editor camera and discards the test, including live edits. Close an open panel or conversation before using **Escape** to stop. Make permanent changes after stopping. [The Brass Seal](./brass-seal.md) walks through a complete playtest.

## Edit text

When a field opens, its current value is selected. Type to replace it or click to put the caret inside the text. Drag or hold **Shift** with the arrow keys to select a range. Double-click a word to select it. Use **Ctrl+A** to select all, **Ctrl+X** to cut, **Ctrl+C** to copy, **Ctrl+V** to paste and **Ctrl+Z** to undo. On Mac use **⌘**. **Shift+Ctrl+Z** redoes a change.

<Screenshot file="brass-text.png" alt="The word Warden is selected inside a line of dialogue." />

Press **Enter** to apply or **Escape** to cancel. In dialogue, **Shift+Enter** inserts a line break. Long speeches can run to 512 characters. The player reads them a page at a time.

## Save a project

Choose **Save** on the toolbar before closing. The local `.efl` file stores maps, links, arrivals, clock settings, styles and replacement artwork. The camera, preview doors and selection are temporary.

This prototype has no autosave. Keep a backup of projects you care about while the file format is evolving.

## Menus and shortcuts

The menu bar lists the shortcuts beside each command. In **Play**, the first pair starts at the project start, the second pair starts here and **Stop Play** sits below the last divider. Use **⌘** in place of **Ctrl** on Apple keyboards. The single-letter tools above also work without modifiers in Plan.

| Menu | Commands |
| --- | --- |
| File | **Ctrl+N** New Project · **Ctrl+Shift+N** New Blank Project · **Ctrl+O** Open · **Ctrl+S** Save · **Ctrl+Shift+S** Save As |
| Edit | **Ctrl+Z** Undo · **Ctrl+Shift+Z** Redo · **Ctrl+C** Copy Artwork · **Ctrl+V** Paste · **Ctrl+F** Find Brush |
| View | **Ctrl+1** Plan · **Ctrl+2** 3D · **Ctrl+3** Plan + 3D · **Ctrl+0** Fit Plan |
| Tools | **Ctrl+Shift** with **B** Place, **E** Erase, **I** Pick, **R** Room or **V** Select |
| Play | **Ctrl+P** Play in Editor · **Ctrl+Shift+P** Full Screen Play · **Ctrl+K** Play Here in Editor · **Ctrl+Shift+K** Full Screen Here · **Ctrl+.** Stop Play |
| Help | **Ctrl+/** Creator’s Guide |

On Windows and Linux, use **Ctrl+U** for [Check for Updates](./updates.md) and **Ctrl+Q** to quit. On Mac, use **⌘Q** to quit.

## Save a play session

In desktop Play open **Journal** and choose **Save** or **Restore**. Finish any conversation first. There is one local checkpoint per version of the authored project. Saving again replaces it. The checkpoint keeps the live maps, positions, door states, clock, inventory, conditions and journal. Stop returns you to your original project. Enter Play and restore to continue testing. Changing the authored project starts a different checkpoint slot.

---
title: Working in the editor
description: Switch between Plan and 3D, navigate with the keyboard or trackpad, find brushes and save projects.
---

Use **Plan** for the layout, **3D** for the view at eye level and **Plan + 3D** to keep both on screen. **Tab** switches between Plan and 3D.

<Screenshot file="mixed.png" alt="Plan + 3D with the Crypt plan over the first-person view, brushes on the left and the light inspector on the right." />

## Move around the map

In Plan, choose **Select** and drag the mint-green player marker to a walkable tile. Switch to **3D** to see the room from that spot. The marker is also available in the inset plan.

| Action | Controls |
| --- | --- |
| Pan the plan | Slide two fingers, right-drag or use WASD in Plan |
| Zoom at the pointer | Pinch, scroll the wheel or use ⌘-scroll on Mac |
| Recenter the plan | **Fit** or **F** in Plan |
| Walk and turn in 3D | **W/S** to walk, **A/D** to turn, **Q/E** to sidestep |
| Open a nearby door in 3D | **F** or **Use** |

## Work with brushes

Open **More** beside a category for the full set. Press **/** to search by name, role or ID such as `#43`. Select a brush, then click or drag on the plan. One undo reverses one stroke.

- **V** selects an object so you can change its properties.
- **B** paints with the current brush.
- **I** samples a brush already on the map.
- **E** in Plan erases the top layer.
- **R** draws a rectangular room. Interior maps add walls around the floor.

For a wide patch of ground, use the [terrain brush](./terrain.md).

## Save a project

Choose **Save** on the toolbar before closing. The local `.efl` file stores maps, links, arrivals, clock settings, styles and replacement artwork. The camera, preview doors and selection are temporary.

This prototype has no autosave. Keep a backup of projects you care about while the file format is evolving.

## Menus and shortcuts

The menu bar lists the shortcuts beside each command. Use **⌘** in place of **Ctrl** on Apple keyboards. The single-letter tools above also work without modifiers in Plan.

| Menu | Commands |
| --- | --- |
| File | **Ctrl+N** New Project · **Ctrl+O** Open · **Ctrl+S** Save · **Ctrl+Shift+S** Save As |
| Edit | **Ctrl+Z** Undo · **Ctrl+Shift+Z** Redo · **Ctrl+C** Copy Artwork · **Ctrl+V** Paste · **Ctrl+F** Find Brush |
| View | **Ctrl+1** Plan · **Ctrl+2** 3D · **Ctrl+3** Plan + 3D · **Ctrl+0** Fit Plan |
| Tools | **Ctrl+Shift** with **V** Select, **B** Paint, **E** Erase, **I** Pick or **R** Room |
| Play | **Ctrl+P** Start Play · **Ctrl+.** Stop Play |
| Help | **Ctrl+/** Creator’s Guide |

On Windows and Linux, use **Ctrl+U** for [Check for Updates](./updates.md) and **Ctrl+Q** to quit. On Mac, use **⌘Q** to quit.

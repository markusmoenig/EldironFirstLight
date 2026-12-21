---
title: Choosing a perspective
description: Play in 2.5D top down on the road, enter the Crypt in first person and switch to isometric in the Tavern.
---

Try the road to the Crypt from above. You can see both entrances from the bridge, then walk through the stone gate and find yourself at eye level inside.

<Screenshot file="bridge-top-down.png" alt="The Traveller on the bridge in 2.5D, facing the road to the Crypt and the Tavern." />

## Preview the scene

In **3D** or **Plan + 3D**, use the three icons at the upper left of the viewport. The editing tools stay at the lower left.

- **Eye** shows the scene in first person.
- **Grid** shows a **2.5D top-down** view. The floor tiles stay square, walls rise diagonally and characters stand upright. Use **Plan** for a flat layout.
- **Cube** shows an isometric cutaway.

<Screenshot file="viewport-cameras.png" alt="The three camera icons above the Tavern, with the grid highlighted for a 2.5D preview and the editing tools at the lower left." />

The icons only change your preview. Both Play modes use the project perspective and any map override. Stop Play to return to your preview and zoom.

## Set the project view

All three perspectives work as the default for your game and as a choice for an individual map. Try a different view for each stop on the road.

1. Select **Overland** in the map strip and choose **3D**.
2. Click **Map** at the bottom right, then **View…** at the top of the inspector.
3. Under **Project perspective**, click **2.5D top down**. Leave **This map** on **Inherit**.
4. Click **Done**. Save the project to keep the choice.

<Screenshot file="perspective.png" alt="Map inspector with 2.5D top down selected for the project and Inherit selected for Overland." />

New projects start in **First person**. New maps inherit your project setting. Changing a perspective here also resets the preview to the view used in Play.

## Walk and turn

In 2.5D and isometric view the camera follows the player. The gold arrow beside the character shows which way you face. Turn it toward the object you want to use. With [directional artwork](./artwork.md#choose-the-number-of-views), the Traveller turns with the arrow. Switching cameras changes which side of a guard you see while the guard keeps facing the same way on the map.

| Control | Action |
| --- | --- |
| **W / S** | Walk forward or backward |
| **A / D** or drag horizontally | Turn while the camera keeps its angle |
| **Q / E** | Step sideways |
| **F** | Use the door, object or character ahead |
| Scroll or pinch over the scene | Zoom the isometric or top-down view |

Zooming changes your view for this session. The inset plan has its own zoom. In the editor, click a visible tile or sprite with the usual tools. Switch to its floor to edit something on another storey.

## Enter the Crypt in first person

Select **Crypt**. Open **Map → View…** and choose **First person** under **This map**. Leave the project setting on **2.5D top down**.

Start **Play → From Start**, cross the bridge and follow the path to the stone gate. Face the door and press **F**. The Crypt opens in first person. Return through the entrance to see Overland in 2.5D again. The same settings apply in both [Play modes](./editor.md#test-your-adventure).

Stop Play and try **Isometric** under **This map** to see the layout below. Choose **Inherit** to follow the project setting again.

<Screenshot file="iso-crypt.png" alt="The cutaway Crypt with low foreground walls, a chest, the Warden and blue torchlight in the burial chamber." />

## See the upper floor

Select **Tavern**, open **Map → View…** and choose **Isometric** under **This map**. Start Play and walk into the Tavern. Follow the stairs to the gallery. You can see the hall below the railing. Walk underneath the gallery and the floor above the player cuts away. The cellar has its own enclosed view.

<Screenshot file="iso-tavern.png" alt="The two-storey Tavern with the stairs, upper gallery and firelit hall visible together." />

The camera hides ceilings and beams and lowers foreground walls. You still need the door to get through a wall. Switch to first person to inspect [ceiling tiles and beams](./floors.md#ceilings). In 2.5D you see the current floor and stairs leading down. All three views keep the same room heights, artwork and lights.

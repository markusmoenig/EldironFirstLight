---
title: The Brass Seal
description: Make a short first-person adventure from a blank project. Hide a key in a chest, lock a door and give the Warden two endings to a conversation.
---

import useBaseUrl from '@docusaurus/useBaseUrl';

A skeleton waits behind a locked door. The key lies in plain sight. The real decision comes after you open the door. Will you free the Warden?

Build the adventure below in First Light 0.2.1, or <a href={useBaseUrl('/examples/the-brass-seal.efl')} download="The Brass Seal.efl">download the finished project</a> and open it with **File → Open**. Use **Save As** to keep a copy for experiments.

<Screenshot file="brass-editor.png" alt="The starting room in Play in Editor. A chest sits to the right of an oak door between two torches." />

## Draw the room

1. Choose **File → New Project → Blank Project**. Stay in **Plan**. The green arrow is the editor camera. Move the pointer over the grid and read X and Z at the lower right. North is up, towards smaller Z values.
2. With **Room** active, drag from **(−4, −5)** to **(4, 5)**. This gives you nine tiles across and eleven deep. The ceiling and outer walls appear automatically. Press **F** to fit the plan if you need more room.
3. Press **V** for Select. Drag the green arrow to **(0, 3)**. Leave it facing north.
4. Open **Map** at the lower right. Click the map name and type *The Brass Seal*. Press **Enter**, then click **Set arrival at camera**. Close **Map**.

The plan below shows the whole interior. Each character is one square. The top row is Z −5. The door and the player are on the center column, X 0.

```text
..t.W.t..
.........
.........
####D####
..t..Ct..
.........
.........
.........
....^....
.........
.........
```

## Divide the room

In **Tiles**, press **/** and type a brush number including the #. Click the result, then click the plan to place it. Press **/** again for a fresh search.

| Mark | Brush | Where to put it |
| --- | --- | --- |
| # | Wall `#171` | At Z −2, paint from X −4 to −1 and from X 1 to 4. Leave the middle open. |
| D | Oak door `#389` | (0, −2) |
| C | Chest `#712` | (1, −1) |
| t | Wall torch `#294` | Click the wall at (−2, −2) and (2, −2). Then place two lights on the back row at (−2, −5) and (2, −5). |
| W | **Actors → Warden** | Click the Warden in the left library and place him at (0, −5). |

The first two torch symbols appear one square towards the camera. The flame and light need space on the exposed side of the wall. Switch to **Plan + 3D** to check the view.

## Give the chest and door a job

1. Choose **Tiles**, press **V** and select the chest on the plan. In the right sidebar, expand **Behavior** and choose **Object**. Use the arrows beside **None** to select **Open chest**.
2. Expand **On Interact**. You should see **Give item**, **Brass key** and **Quantity 1**. The chest remembers when you take the key.
3. Select the door. Under **Behavior → Object**, choose **Unlock door**. Its graph already checks for the brass key and tells the player what is missing.

<Screenshot file="brass-plan.png" alt="The selected chest and its Open chest behavior. Give item awards one brass key." />

Press **Enter** to start a test. Walk up to the door with **W** and try **F**. It should stay locked. Face the chest, press **F** to take the key and try the door again. Press **Stop** before editing the Warden.

## Ask the player a question

1. Press **V** and click the Warden **on the plan**. Open **Graph** beside **On Interact**. Choose **Copy for this placement** so other Wardens keep their greeting.
2. Select the **On Interact** card. Change **Prompt** to *Free the Warden*. This is what the player sees when they approach.
3. Select the greeting card and click **Delete**. Click the output dot on the right of **On Interact**, then choose **Ask yes / no** under **Conditions**. Click its question in **Properties** and enter *Break the brass seal?*
4. Click the green **Yes** dot, then **Show dialogue** under **Actions**. Enter *The Warden is free.* Click that card’s output and scroll down the Node Library to **Finish adventure**.
5. Click the red **No** dot on the question. Add a second **Show dialogue** with *Another century, then.* Leave its output empty so the player can come back.

<Screenshot file="brass-graph.png" alt="On Interact leads to a diamond. Yes shows a farewell and finishes the adventure. No shows a different line and stops there." />

Click **Arrange**, then **Fit**. Use **Test Yes** and **Test No** to trace the two paths. Choose **Apply** in the graph toolbar and **File → Save**. The file contains the room, its arrival and the three interactions.

## Play it through

Press **Shift+Enter** for Full Screen Play. Take the key, open the door and walk up to the Warden. Face him and press **F**.

<Screenshot file="brass-choice.png" alt="The Warden asks whether to break the brass seal. The player can choose Yes, No or Cancel." />

Choose **No** first. Read his reply and speak to him again. Choose **Yes** and dismiss the farewell with **Done** to see the completion screen.

Try moving the chest to the far side of the door. Play **From Start** and see why the key is now impossible to reach. Undo the move, then try [adding a second way through the door](./behavior.md).

---
title: Your first walk
description: Explore the starter valley, enter the tavern and open the Crypt gate in Play.
---

Choose **New Project → Starter World**. You start on **Overland**, looking down at the plan. Press **Play** to stand on the hill above the bridge.

<Screenshot file="valley.png" alt="The road from the hill crosses a timber bridge toward two torchlit buildings." />

## Cross the bridge

Hold **W** to go forward. Steer with **A** and **D**, or drag to look around. Use **S** to back up and **Q** and **E** to sidestep. On iPad, use the movement buttons.

Follow the path downhill. On the far side of the bridge, turn right toward the timber building. Walk into the lit doorway. A short fade takes you into the tavern.

In the development build, talk to the innkeeper by the fireplace. Buy a lantern and use it from **Bag** to light the trip downstairs. You can [change what the innkeeper sells](./libraries.md#try-the-innkeepers-graph).

## Look down from the gallery

<Screenshot file="tavern.png" alt="Wooden stairs on the left climb to a gallery above the stone fireplace." />

Take the stairs on the left. Look back at the tables from the gallery, then come down and walk under it. The ramp on the opposite side leads to the basement. Approach it from the north and walk south.

The hall, gallery and basement all fit on [one map](./floors.md). Only the trip through the front door changes maps.

## Find the Crypt

Leave through the door behind your original starting position. At the fork, head north between the gravestones. At the gate, press **F** or tap **Enter Crypt**. This entrance [waits for you to use it](./maps.md#connect-two-doors).

## Find the brass key

In the development build, turn right as you enter the Crypt. Approach the chest in the northeast corner of the first room. Press **F** or tap **Open chest**. Your brass key appears below the Stop button. Try the chest again. It stays empty.

The key opens the door in the east passage toward the Vault. The west passage leads to the Cellar. Head north through the door in the first room to find the Warden.

<Screenshot file="crypt-encounter.png" alt="The Warden in the Crypt after speaking to the player. The player holds a brass key and has 14 HP." />

Talking to the Warden costs six health points. Press **H** or tap **Heal** to restore up to eight HP for four MP. Casting at full health costs nothing. Press **Stop** or **Escape** to leave Play. Starting again resets your health, inventory and all the chests.

## Change the encounter

Choose **Select** (**V**) and click the skeleton in the Crypt. In **On Interact**, click the line beneath **Say**, type a replacement and press **Enter**. Adjust **Drain HP** or set it to zero for a friendly greeting. Open **On Look** to change what the player sees when examining the Warden. From the arrow beside **Play**, choose **From Here → Play in Editor**. Face the Warden and try **O** to look and **F** to interact.

<Screenshot file="crypt-rules.png" alt="The Warden’s On Interact and On Look events, each with a Graph button. The greeting and health cost are visible." />

Use the arrows to assign an interaction to another placed object. Choose **None** to remove it. Ordinary doors can use the key check. A door linked to another map keeps its travel action.

Changes apply to every placement that uses the same behavior. Changing **Quantity** under **Give item** changes both reward chests. Each still opens separately. Choose **Spells → Heal** to edit the healing spell. Use Undo to revert a change. Open the [behavior graph](./behavior.md) to change the order of the steps or spend the key when the door opens.

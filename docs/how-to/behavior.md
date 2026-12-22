---
title: Behavior graphs
description: Connect an interaction to a key check, change a reply, and test both branches of a locked door in the Crypt.
---

For a first project, [build The Brass Seal](./brass-seal.md). The examples below use **New Project → Starter World**. To test one room, move the camera into it and use the arrow beside **Play** to choose **From Here → Play in Editor**.

## Give the Warden a reply

Open **Crypt**, choose **Actors**, press **V** for Select and click the Warden on the map. The right sidebar shows **On Interact** and **On Look**. Click an event name to expand its steps. The **Graph** button beside it opens just that event.

<Screenshot file="actor-events.png" alt="The Warden selected on the map with separate Graph buttons for On Interact and On Look and editable steps on the right." />

1. Choose **+ Event → On Talk**. The picker lists the events the Warden still needs.
2. Choose **+ Add step → Say**, click the text below the step and type a reply. Press **Enter**.
3. Open **Graph** beside **On Talk**. Only the new reply appears. Move the card and choose **Apply**.
4. In Play, face the Warden. **T** gives the new reply, **O** describes the skeleton and **F** runs the original greeting and health cost.

Use the arrows under a step to change its settings. Click the step name to focus that card in the graph. Adding a check opens a draft where you can connect both outcomes. **Remove event** deletes just the expanded event. **Undo** restores it.

## Inspect the Crypt door

Choose **Tiles**, press **V** and select the oak door in the east passage. Choose **Graph** beside **On Interact**. If you placed a new door, use the arrows under **Behavior** to choose **Unlock door** first.

<Screenshot file="event-graph.png" alt="The east door checks for a brass key. The Yes output of the diamond unlocks it and No leads to a message." />

## Change the locked-door reply

1. Select the purple **Show dialogue** card. Click the text on the right, type a new reply and press **Enter** or **Apply** on the keyboard dialog.
2. Choose **Apply** in the graph and enter Play. Approach the east door without opening the chest. Press **F** to read your reply.
3. Open the chest in the first room and try the door again. **Has item** now takes the green **Yes** connection. The door opens and you keep the key.

## Spend the key

Select the green **Yes** output of **Has item** and choose **Take item**. The editor inserts it between the check and **Unlock door**. Apply and try the walk again. This time the key disappears from your inventory. The door remains unlocked even after you close it.

## Edit a graph

- Drag a card to move it. Drag the background to pan. Use the trackpad to pan or pinch to zoom. **Arrange** lays out the branches again. **Fit** centers all the steps.
- Drag an output to another card, or tap the output and then the destination. Each output has one destination. Several incoming paths can meet on one card.
- Choose an output and **Disconnect output** to clear a wire. Use **Delete** in Properties to remove the selected card. Removing an ordinary step preserves its connection to the following step.
- A cream dot continues to the next step. A check has green **Yes** and red **No** outputs. Both must lead somewhere. Connect every card to the event and remove loops before applying.
- **Undo** and **Redo** work inside the draft. **Cancel** discards it. **Apply** saves the event and its layout as one editor change.

## Test a vault door

<Screenshot file="vault-graph.png" alt="The Side vault door example has a Dexterity check in a diamond. Yes opens the door and shows a message. No explains the required skill." />

This is a second example you can build on a copy of the Crypt door. Add **On Pick** and open its graph. Add **Attribute check**, choose **DEX** and set the threshold to 10. Connect **Yes** to **Open door** followed by **Show dialogue**. Connect **No** to a different message. **G** attempts the pick in Play.

**Run** traces an authored draft with a fresh character. During Play it uses a copy of the current player and fixture state. **Test Yes** and **Test No** force branch outcomes. The highlighted route never spends the real character’s items. For a test with your actual inventory, enter **Play in Editor**, face the door and choose **Edit On Pick**. The heading changes to **Live scripting**. Applying this edit affects the current session. Stop restores the authored graph.

## Reuse one event

Choose **Copy** under Properties or press **⌘C** on Mac or **Ctrl+C** elsewhere. Open a different event in the project and choose **Paste**. This replaces the steps, connections and layout in that draft. The receiving event keeps its trigger. Pasting between two change events also copies the watch settings. Use **Undo** to reverse the paste or **Apply** to save.

To edit a moving actor, open **Journal → Scripts** during Play. Choose a row by name, event and current position. You can edit the actor’s existing routine this way even when it has walked out of view. Stop Play to discard live edits.

## Shared events

The inspector and the graph edit the same event. Choose **Copy for this placement** before changing just one of the two reward chests. This copies all events for the placement and keeps the current prompt. Select **On Interact** to change the prompt if needed. Item, actor and spell definitions still belong to the project.

A chest with **Give item** in **On Interact** awards its stack once. For a repeatable conversation, guard gifts with a quest stage or a flag. **Take item** spends one. **Drain HP** leaves at least one HP on a living character. **Cast spell** checks the chosen spell against the player’s spellbook, level, MP and reagents. If a payment fails, earlier health and item changes in that interaction are cancelled. When a path contains several dialogue lines, **Next** or **Enter** advances through them in order after the final choice.

See [Your first walk](./first-walk.md) for the Warden and the starter healing spell.

## On Use and On Cast

Open an item or spell in its library, then choose **On Use · Graph** or **On Cast · Graph** in **Details**. The **Cast spell** card in an encounter follows that same spell graph. [Edit Fireball or give a potion a second action](./libraries.md#edit-a-spell-graph).

A **Cancel** card ends its branch and discards everything done on that path, even if the potion was already used or an earlier node dealt damage. A failed payment has the same result. Mana and ingredients are checked before the first action and again when the path finishes. A successful path pays once.

**Run**, **Test Yes** and **Test No** highlight the route through the graph. Use Play to check the actual target, inventory, timing and map effects.

## When events run

Each event saves its own cards, wires and layout. Select the **On Interact** entry card to set the prompt and speaker for the behavior. Scroll the **Node library** or use the arrows at its foot. Click a node to add it or drag it onto the canvas. Conditions appear as diamonds and actions as cards.

| Event | When it runs in Play |
| --- | --- |
| On Interact | Face the placement and use **F** or its prompt. |
| On Start | First visit to that map and storey during this Play session. |
| On Enter | Step onto the placement’s tile. Use a walkable object. |
| On Step | Each tile crossed on the current storey. |
| On Use Item | Choose an item from the bag while facing this placement. Check **Used item** and use **Take item** if it should be spent. |
| On Talk, Look, Search, Pick | Face the placement and choose the corresponding action. The keys are **T**, **O**, **Z** and **G**. |
| On Attack, On Defeated | Attack the target with **X** or the Attack button. Defeat runs when the target reaches zero HP. |
| On Death, On Revival | The player falls or chooses to revive at the current map entrance. |
| On Change | A watched value changes in the specified way. Add the event again for another independent watch. |
| Routine | Each movement step. Use conditions to select movement or reaction. |

## Steps by group

| Group | Steps |
| --- | --- |
| Basics | Check, give or take an item. Say a line, ask a yes/no question, cast a spell, drain HP or unlock a door. |
| Tests | Always, Missing item, Used item, Chance, Time range, Time of day, Reaction is, Attribute test and Property test. |
| Quests | Set, clear or test a flag. Start, update or complete a quest. Test for active or completed quests. Modify a named property. |
| Actors | Stand guard, Wander, Stay put, Set reaction, Stock shop, Healer, Teach spell, Offer to join, Choose spell, Award XP and Award gold. |
| World | Open door, Set blocking, Hide object, Deal damage, Travel, Walk to, Finish adventure, Earthquake, Play sound, Color FX and Clear color FX. |

Click the selected step’s text or number to replace it. Use the arrows to choose an item, a spell or a destination. Picking a spell on **Cast spell** spends the player’s normal costs. **Teach spell** adds it to the spellbook. [The library](./libraries.md) holds their definitions.

**Ask yes / no** pauses for an answer. **Cancel** drops pending changes. Chain **Stock shop** steps to offer several items in one visit. **Healer** asks before charging a fee. XP and gold awards pay once per player, placement, event and card.

For a quest, use the same name on each card. **Start quest** opens stage one. **Update quest** sets a stage number. **Complete quest** moves the entry to the completed list. Open **Journal** with **V** to check progress. Flags are yes/no values. Named properties start at zero. **Modify property** can add, subtract or set a value. Choose the target, property and comparison in **Settings**. Attribute checks include points earned in Play.

Time ranges use whole hours on the map clock and exclude the end hour. A range from 21 to 5 crosses midnight. Day starts at 06:00, dusk at 18:00 and night at 21:00. Chance uses a percentage from zero to 100.

**Open door** opens the door now. **Unlock door** also lets everyone open it again. **Deal damage** can kill the player. **Travel** uses the map entrance or a named destination. An occupied destination can use the nearest free cell within its radius. **Walk to** guides the speaker toward tile X and Z on the same floor, one step at a time. The actor routes around obstacles. **Play sound** offers three cues and named project sounds. **Color FX** can apply a style grade to the scene or a local target. **Finish adventure** shows the completion screen after the player dismisses any preceding dialogue. In **Show dialogue**, press **Shift+Enter** for a new line.

## Dialogue portraits

To give the Innkeeper something to say before trading, add **On Talk** to his shared events. In that graph, connect the entry to **Show dialogue**. Type *The old road still leads to the crypt.* Press **Shift+Enter** and add *Take a lantern. The steps are steep.* Apply the graph and choose **Talk** while facing him in Play. His **On Interact** graph still [runs the shop](./libraries.md#try-the-innkeepers-graph).

<Screenshot file="tavern-dialogue.png" alt="The Innkeeper’s portrait and name beside two lines of dialogue about the road to the Crypt." />

Short remarks appear briefly while you keep moving. Longer speeches, explicit line breaks and sequences of dialogue cards open a panel. Click **Next** or **Done**, or press **Enter**. The speaker stays with each page. **Ask yes / no**, **Healer** and **Stock shop** use the same portrait.

The event supplies the speaker. Enter just the words they say. First Light draws the name and [humanoid portrait](./libraries.md#character-creator) automatically. Actors set to **Sprite** and games using Classic show the actor’s sprite. Events without a speaker, such as a door description, use the full width for text.

## Warn the player once on low health

<Screenshot file="watch-graph.png" alt="The Warden watches the player’s health. Falling below 15 sets a Wounded flag." />

1. Select the Warden, add **On Change** and open its graph. Set **Target** to **Player**, **Property** to **Health**, **Watch** to **Falls below** and **Value** to 15.
2. Add **Set flag** and name it **Wounded**. Apply the graph.
3. Add another **On Change**. Choose **Flag**, type **Wounded** and watch for **Becomes** with value 1. Add a message such as “Find a healer before you go deeper.”
4. Enter the Crypt with full health and talk to the Warden. The first hit takes you from 20 to 14. The second hit leaves you below 15, so it does not cross the threshold again.

In a change event, use `{previous}`, `{current}` and `{amount}` in dialogue. The amount is the absolute difference. The engine samples initial values on entry. Each watch can run once in a chain of changes. **Self** reads the current placement. A variable on one guard can change without changing another guard who shares its graph.

## Place a trigger or fixture

Select a cell under **Tiles** and expand **Behavior**. Choose **Tile** for a marker that stays when the floor is repainted, **Ground** for a rule tied to that cell’s floor artwork, or **Object** for a placed character or prop. When the player enters a cell, the marker runs first, followed by the object and the ground. Travel ends the old map’s pending events.

Use **Rules** below **Map** for doors, chests, traps, chairs, beds, levers, pressure plates, secret passages, books and production. A lever or plate points to X and Z on the current floor. Set a door or chest key to require that item in the bag.

Under **Locations**, save the selected cell and storey. A location radius defines a wandering area. In a guard’s **Routine**, connect a time range to **Walk to** or **Wander**. Set destination, radius and pauses in the node’s **Settings**. **Travel** moves the player. Under **Flags**, search by name or description, rename a flag or jump to a placement that uses it. Under **Sounds**, name a cue, pick a waveform, set the starting and ending frequency and audition it. Choose the cue under **Play sound → Settings** or **Earthquake → Settings**.

## Count hits and show damage

1. In **Rules → Flags**, choose **Show variables** and create a variable named *Hits*. Add an **On Change** event that watches **Player → Health → Decreases**.
2. Add **Modify property**, enter *Hits* and set **Add** to 1. The variable list shows placed references and lets you rename this counter throughout the project.
3. Connect **Color FX**. In **Settings**, choose **View**, **Change amount**, **Full strength at** 5 and a short duration in steps. Choose a **Style FX** grade or leave **Use tint** selected. A hit for two HP now applies 40 percent of the chosen strength.

Use **Property** or **Inverse property** for a continuously updated effect. A change event can also drive strength from **Previous** or **Current**. **View** follows the player across maps, **Map** stays on the current map, **Location** uses a named area, **Tile** stays where the event ran and **Self** follows its object. Up to 16 effects can overlap. **Clear color FX** removes the selected grade or all effects on that target.

Set map rain, fog and storm intensity in **Rules → Locations** and watch the same properties on a graph. Rain and storm visuals appear outdoors. Fog also works inside. **Set blocking → Tile default** clears the placement override and uses the [project’s tile settings](./artwork.md#change-tile-blocking) again.

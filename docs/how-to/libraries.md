---
title: Actors, items and spells
description: Create characters, equipment, consumables and magic. Choose First Light artwork, place a character and test a shop in Play.
---

In the development build, the left sidebar has four tabs. **Tiles** shows the brush palette. **Actors**, **Items** and **Spells** list the definitions in your project. Choose a row to edit it in the right inspector. The map stays visible in Plan, 3D and Plan + 3D.

Choose **+ New** or **Duplicate** to create an entry. Click the name in the inspector to rename it. Use the buttons to change numbers or click a number to type a replacement. **Delete** checks for references in maps, graphs and other definitions. Changes use the editor’s usual Undo, Redo and Save commands.

<Screenshot file="artwork.png" alt="A selection of character sprites, inventory items and spell symbols from First Light." />

Each of the 70 starter items and 52 spells has its own icon. Try replacing the dagger. The throwing knife and hunting knife keep their own drawings, even with Classic artwork.

Click the picture beside the name to open the artwork picker. Use the arrows beneath the grid to browse First Light’s brushes. For actors and items, [pasting artwork](./artwork.md) updates the shared brush. For spells, paste a 16 × 16 or 32 × 32 image to replace only that spell’s icon. **Artwork → Restore tile icon** clears the replacement. Copy uses the visible icon.

<Screenshot file="actor-art.png" alt="The actor list stays on the left and the artwork picker opens on the right beside the Crypt." />

## Put an actor in the tavern

1. In Plan, open **Tavern** and choose **Actors** above the brush palette.
2. Choose **+ New**. Give the actor a name and pick a sprite under **Art**.
3. Choose **Shared events**, open **Graph** beside **On Interact**, select **Show dialogue** and replace the greeting. **Apply** returns to the same sidebar.
4. Click an empty floor tile. Click another to place a second instance. Press **V** to switch to Select, then click either actor to see its events on the right.
5. Use the arrow beside **Play** and choose **From Here → Play in Editor**. Face the actor and press **F** or tap the prompt.

<Screenshot file="actors.png" alt="The Warden is selected on the left. The right inspector shows attributes, reaction and movement while the Crypt remains visible." />

The library edits the shared definition. Every new placement starts with its events. In a blank project the Warden gives a friendly greeting. The six HP toll and directions to the east door belong to the starter Crypt. To give one character a different line, switch to **Tiles**, select that placement on the map, open **Graph** and choose **Copy for this placement**. This copies every event for that placement. A duplicate in the library has its own events and statistics.

**Make player** picks the actor you control when you start Play. Strength adds melee damage. Dexterity affects hit chance. Intelligence sets the player’s maximum MP. Set starting gold in **Stats**. Under **Gear**, click the item name in **Starting inventory** to cycle through items and set the count for each. Zero removes the item. Toggle the spells you want the actor to know. Use the arrows beside **Known spells** to see the next four.

For an NPC, choose a reaction, a movement routine and the XP earned for defeating it. A hostile actor attacks at close range. A hostile guard approaches within six tiles. Wanderers move as you walk. Their weapons and armor affect combat. Their sprites show the artwork you picked.

## Recruit the Scout

Place **Actors → Scout** on an empty floor near your starting point. In Play, face the Scout, press **T** and agree to join forces. Open **Journal** with **V**. The Scout’s row shows HP, MP and XP. Tap the order on the right to cycle through four choices.

| Order | How the Scout acts |
| --- | --- |
| Follow | Follows you and attacks nearby hostiles within weapon reach. |
| Guard | Follows you and intercepts hits within two cells. |
| Hold | Stays on this floor and fights from the current position. |
| Assist | Tries to cast Heal when you fall below half health. |

Open **Spells** with **B**. Tap **Caster** to switch to the Scout and leave **Aid** on the Traveller. Cast Heal after taking damage. The Scout pays the mana cost. Ingredients come from the shared bag. **Aid** selects a recipient for healing, mana restoration or revival. Resting in a bed restores living companions. Use Revive on a fallen member.

## Make one placement different

Under **Tiles**, select a placed actor or pickup. Choose **Rules → Fixture → Make placement variant**. First Light creates a new library entry with its own stats and graphs and keeps the original placement ID. You can now give this one knight heavier armor or this lantern a longer reach. Choose the new entry to paint more copies.

For a group, set **Actors → Rules → Details → Group size**. Enemies appear on nearby free cells. Each defeat grants XP. The last enemy drops the group’s configured item and gold. Turn on **Undead** to make an actor vulnerable to Turn undead.

## Place an item

<Screenshot file="items.png" alt="The Items tab shows the brass key, its price and the chest and door that use it." />

Choose **Items**, select an item and click an empty floor tile in Plan or 3D. Its default graph gives the player one item and hides the pickup. Each placement can be collected once. To put it in a chest instead, switch to **Tiles**, select a chest and change the item on its **Give item** card.

Open **Bag** with **I** in Play. Equip one weapon and one piece of armor. Click **Remove** to unequip. Food and healing potions restore HP. Mana potions restore MP. A light source burns for the number of steps you set. Keys and miscellaneous items can be checked or consumed by a graph. A nearby **On Use Item** event gets the first chance to handle an item.

## Make a spell that consumes an item

<Screenshot file="spells.png" alt="Draw mana restores six MP and consumes one rune stone." />

Open **Spells** and select **Draw mana**. Its effect restores six MP. It costs one rune stone. Click the item name under **Reagents** to change the selected ingredient. Adjust its quantity to add it to the recipe, or set it to zero to remove it.

To try it, give the Traveller a rune stone and enable **Draw mana** on the second page of **Known spells**. In the Crypt, talk to the Warden, then cast **Heal**. Open **Spells** with **B** and cast **Draw mana**. The rune stone disappears and your mana refills.

A spell can restore HP or MP, provide light, absorb damage, strike a nearby actor, unlock a door, or recall you to the map entrance. For an attack or unlock spell, face the target first. The level, MP and entire recipe are checked before spending anything. **H** casts the first learned spell in library order.

## Aim a spell

Give the Traveller **Fireball** under **Actors → Gear**. In Play, face the Warden from a few steps away. Open **Spells**, choose **Aim** and look for the gold reticle. Small gold marks show the blast area. Click a marker or use the left and right arrows to change targets. **Enter** casts and **Escape** cancels. First Light checks the target again before spending MP and ingredients. Pinned shortcuts cast straight ahead.

<Screenshot file="spell-aim.png" alt="The Warden in a Fireball reticle with markers on the Crypt floor and a five MP cost." />

Dispel clears the chosen field cell. **Break seal** removes a magical seal. **Unlock** opens an ordinary lock. **Rat form** temporarily weakens a foe. **Scout map** shows nearby terrain and **True sight** marks discoveries. For **Summon guardian**, choose an actor in **Rules → Details**. **Mirror ally** uses the player’s appearance.

## Try the innkeeper’s graph

<Screenshot file="tavern-trade.png" alt="The innkeeper offers a lantern. The Traveller has 25 gold." />

In the tavern, face the innkeeper near the fireplace and press **F**. Choose **Yes** twice to buy a lantern for eight gold. Open **Bag** and use it. Choose **No** at the first question to hear the healing offer instead.

Choose **Actors → Innkeeper → Shared events** and click **Graph** beside **On Interact**. Select **Stock shop**, scroll to **Actions** in the Node library and add another **Stock shop** card. Pick a different item with the arrows on the right. Apply and talk to the innkeeper again. Both items now appear on the same shop page at their library prices.

See the [graph reference](./behavior.md) for events, conditions and effects.

## Tune a definition with Rules

Select a library entry. Open **Rules** below **Map** and choose **Details**. The arrows at the bottom scroll the panel. **Done** returns to the usual inspector.

- **Actors** lets you filter the library by map. Set alignment, group size, gold and an item drop with a minimum and maximum count. Give a skill a name and a starting rank. Use the same name in a **Property test** with **Skill** selected. In Play, the Journal lists skills, conditions and recruits. Spend level-up points in the Bag.
- **Items** sets reach, named appearances and frame playback. Save the current art with **New appearance**, pick different artwork and save it under another name. Cycle with **Use appearance**. On a light source, choose lit and spent artwork. Light it, drop it on an empty floor and pick it up with **F**. The remaining fuel travels with that lamp. **Put out** saves the rest for later.
- **Spells** sets range, area, duration and a named destination. **Fireball** damages nearby actors within sight of the impact. Try a barrier, dispel it, or summon a guardian. Blink needs open space. Ascend and Descend need a walkable landing on the adjacent storey. Pin a spell in the spellbook to use keys **1–8**. Empty slots leave the style shortcuts available.

## Grow and craft

To make a potion from two herbs, create an herb item. Select the potion, open **Rules → Details**, choose the herb under **Recipe ingredient** and set **Units needed** to 2. Choose a batch size and **By hand** or a station such as **Alchemy**. To require a station, place a prop, select it under Tiles and use **Rules → Fixture** to give it the matching station.

Give the herb a regrowth time in steps. For a renewable plant, set a fixture to **Resource**, select the herb and set the yield. Zero regrowth makes a one-time resource. For a **Crop plot**, also choose a seed, ripe artwork and whether harvesting returns the seed. In Play, press **F** to plant, walk until the crop ripens, then harvest with **F**. Open **Craft** with **C**. Face the required station before crafting. A failed recipe leaves every ingredient in the bag.

## Bake bread with starter supplies

The starter library has 11 actors, 70 items, 52 spells and 16 recipes. Give the Traveller two **Grain** under **Gear**. Put two props nearby. Under **Tiles → Rules → Fixture**, make both crafting stations. Set one to **Millstone** and the other to **Stove**. Use the mill to make two Flour, then face the stove and make a Loaf. The second Flour stays in your bag.

- **Move up** and **Move down** reorder items within a group. **Spell ingredient** groups reagents together and puts them first in the spell recipe picker.
- Under **Rules → Details**, set **Recipe availability** to **Local only** for a specialty. Select the matching station on the map and pick the result under **Local recipe**.
- Set **Growth days** for crops that should ripen with elapsed game time. Zero uses **Regrowth steps**. A bed advances game time by its configured rest hours. Set **Damage / yield** and **Maximum yield** on a resource or plot for a random amount in that range.
- Set **Animate** on a saved appearance to choose its playback. You can rename or remove the active appearance. Changing appearance updates placements that still use the previous artwork.

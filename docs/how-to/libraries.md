---
title: Actors, items and spells
description: Design portraits and sprites in the Character Creator, equip actors and script items and spells with On Use and On Cast graphs.
---

The left sidebar has four tabs. **Tiles** shows the brush palette. **Actors**, **Items** and **Spells** list the definitions in your project. Choose a row to edit it in the right inspector. The map stays visible in Plan, 3D and Plan + 3D.

Choose **+ New** or **Duplicate** to create an entry. Click the name in the inspector to rename it. Use the buttons to change numbers or click a number to type a replacement. **Delete** checks for references in maps, graphs and other definitions. Changes use the editor’s usual Undo, Redo and Save commands.

<Screenshot file="artwork.png" alt="A selection of character sprites, inventory items and spell symbols from First Light." />

Each of the 70 starter items and 52 spells has its own icon. Try replacing the dagger. The throwing knife and hunting knife keep their own drawings, even with Classic artwork.

Click the picture beside the name to open the artwork picker. Use the arrows beneath the grid to browse First Light’s brushes. For actors and items, [pasting artwork](./artwork.md) updates the shared brush. For spells, paste a 16 × 16 or 32 × 32 image to replace only that spell’s icon. **Artwork → Restore tile icon** clears the replacement. Copy uses the visible icon.

<Screenshot file="actor-art.png" alt="The actor list stays on the left and the artwork picker opens on the right beside the Crypt." />

From **Art**, choose **Directions & frames** to [edit the shared character sheet](./artwork.md#preview-character-poses). To turn just one guard, select it on the map and use the **Faces** arrows in **Artwork**. A **Sprite** uses this drawing as it stands. A **Humanoid** shows the items worn by the actor.

## Character Creator

Open **Actors → Traveller → Rig → Character Creator**. For an actor that uses a finished sprite, first select **Humanoid** in **Rig**. If the button is missing, check **Style → Artwork → First Light**. Classic shows the actor’s original sprite.

<Screenshot file="character-creator.png" alt="The Traveller with a short sword and oak shield, eight preset portraits on the left and appearance controls on the right." />

### Make a character

1. Pick a portrait or choose **Randomize**. The actor keeps their name, stats, behavior and equipment. The portrait next to the actor’s name shows your current choices.
2. Under **Appearance**, choose a body, skin tone and face. Try the hair and beard arrows. Cowl, Coif and Veil are cosmetic head coverings. If a helmet hides your changes, choose **Equipment → Head → Empty**.
3. Pick the tunic and leather dyes. Use **Cut** to switch between everyday clothes, a long gown, an apron and other outfits. Body armor covers the base outfit. A cosmetic coif or surcoat gives no protection.
4. Click a figure along the bottom or use the left and right arrow keys to turn. Select **Walk**, **Attack**, **Cast**, **Hurt** or **Fall** to check a pose. Space pauses and resumes the preview. Select the clip again to replay it.
5. Choose **Save preset**, name the look and confirm. The arrows beside **Presets** switch pages. Select **×** on a saved portrait to remove that preset. Actors that already use the look keep it.
6. Choose **Apply** in the upper right to keep the changes, then save the project. **Cancel** or Escape discards the whole session, including changes to the preset list. **Reset** restores the actor’s original appearance and gear while keeping your preset edits.

Undo and Redo work inside the creator. After Apply, one Undo restores the previous actor and preset list. Presets belong to this project. To dress a second actor the same way, open their creator and choose the saved portrait.

<Screenshot file="character-lineup.png" alt="The eight starter looks in the same order as the presets, with each portrait above its unarmed game sprite." />

### Try equipment

Use the **Equipment** tab to cycle through compatible items in each slot. Protection updates as you change armor. Apply adds one copy of each missing item to the actor’s bag. Choosing **Empty** leaves owned items in the bag.

<Screenshot file="creator-equipment.png" alt="The Scout look on the Traveller with a sword and shield, showing the four equipment slots and total protection." />

The Traveller starts unarmed. To reproduce the first picture, [make a short sword](#give-an-item-a-worn-appearance), then choose it under **Main hand** and select **Oak shield** under **Off hand**. Try the same character in Play with the [2.5D or isometric camera](./perspective.md). In first person, open the bag to see the hero’s portrait. Other humanoids appear in the world. Their portraits appear in dialogue, shops and party orders.

## Equip a humanoid

[Try the animated rigging example](/#characters). Select **Attack** and compare the sword and shield with the axe and shield. Turn the character to see which hand passes behind the body. Both outfits use the same poses.

Try the Crypt knight first. Open **Actors → Crypt knight → Rig**. The knight starts with an iron hammer and a chain shirt. The Traveller, Scout, Innkeeper and Apothecary also use the humanoid rig in new projects.

1. Choose **Humanoid**. Use the arrows beside the preview to turn the character. The arrows below it switch between idle, walking, attacking, casting, taking a hit and falling. Click the name to replay a clip.
2. Open **Off hand** and choose **Oak shield**. Set **Body** to **Plate mail** and **Head** to **Hood**. These items appear on the preview and on placed copies of the knight.
3. Choose **Empty** in a slot to take an item off. The item stays in the starting inventory under **Gear**. Selecting an item you don’t own yet adds one copy. Reducing its quantity to zero also clears the slot.
4. To dress the hero, choose **Traveller → Rig**. Equip a dagger and shield. Start Play in [2.5D or isometric view](./perspective.md), open the bag with **I** and remove the shield. Close the bag to see the change.

<Screenshot file="humanoid-rig.png" alt="The Crypt knight holding a hammer and shield, with plate mail and a hood selected in the Rig inspector." />

The rig uses the same body for heroes, NPCs and companions. Choose **Sprite** to return to the drawing under **Art**. Your equipment choices stay saved. Classic uses the sprite. In first person you can see other actors’ equipment, but the hero’s hands and weapon are outside the view.

### Give an item a worn appearance

In **Items**, duplicate **Dagger** and call the copy **Short sword**. Under **Details**, set the **Main hand** drawing to **Sword**. Change **Base damage** independently. Under **Artwork**, choose the icon that appears in the bag. Now select the sword under **Actors → Traveller → Rig → Main hand**.

| Item type | Drawing choices | Slot |
| --- | --- | --- |
| Melee weapon | Sword, dagger, axe, hammer, flail, staff | Main hand |
| Ranged weapon | Bow, dagger, stone, bomb | Main hand |
| Armor | Shield, buckler | Off hand |
| Armor | Tunic, robe, leather, chain mail, plate | Body |
| Armor | Hood, helmet | Head |

The drawing determines the slot. Changing an item to a different slot clears the old assignment. Equip it again in the new slot. A shield, body armor and a helmet each add their protection to physical defense.

<Screenshot file="humanoid-gear.png" alt="The same body unarmed, in leather with a dagger, wearing plate with a sword, in chain mail with an axe, carrying a bow and wearing a robe with a staff." />

**Grips** opens the [shared hand positions](./artwork.md#place-the-hands) with the current equipment visible. Changes affect all humanoids using that frame and angle. The current set uses one shared attack motion. You can choose a built-in model for each item. Pasting an icon changes the inventory picture only.

## Put an actor in the tavern

1. In Plan, open **Tavern** and choose **Actors** above the brush palette.
2. Choose **+ New**. Give the actor a name and pick a sprite under **Art**.
3. Choose **Shared events**, open **Graph** beside **On Interact**, select **Show dialogue** and replace the greeting. **Apply** returns to the same sidebar.
4. Click an empty floor tile. Click another to place a second instance. Press **V** to switch to Select, then click either actor to see its events on the right.
5. Use the arrow beside **Play** and choose **From Here → Play in Editor**. Face the actor and press **F** or tap the prompt.

<Screenshot file="actors.png" alt="The Warden is selected on the left. The right inspector shows attributes, reaction and movement while the Crypt remains visible." />

The library edits the shared definition. Every new placement starts with its events. In a blank project the Warden gives a friendly greeting. The six HP toll and directions to the east door belong to the starter Crypt. To give one character a different line, switch to **Tiles**, select that placement on the map, open **Graph** and choose **Copy for this placement**. This copies every event for that placement. A duplicate in the library has its own events and statistics.

**Make player** picks the actor you control when you start Play. Strength adds melee damage. Dexterity affects hit chance. Intelligence sets the player’s maximum MP. Set starting gold in **Stats**. Under **Gear**, click the item name in **Starting inventory** to cycle through items and set the count for each. Zero removes the item. Toggle the spells you want the actor to know. Use the arrows beside **Known spells** to see the next four.

For an NPC, choose a reaction, a movement routine and the XP earned for defeating it. A hostile actor attacks at close range. A hostile guard approaches within six tiles. Wanderers move as you walk. Humanoids display their starting equipment. Use a placement variant to equip just one guard.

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

Open **Bag** with **I** in Play. Equip a weapon, a shield, body armor and a head covering. Click **Remove** to unequip. Food and healing potions restore HP. Mana potions restore MP. A light source burns for the number of steps you set. Keys and miscellaneous items can be checked or consumed by a graph. A nearby **On Use Item** event gets the first chance to handle an item.

## Script an item

Choose **Items → Red potion → Details → On Use · Graph**. Select **Built-in effect**, then add **Show dialogue** from the node library. Type “The pain fades.” and choose **Apply**. Give a potion to the Traveller, take some damage and use the potion from **Bag**. The potion heals once and the message appears.

<Screenshot file="on-use.png" alt="The Red potion runs its built-in effect, then shows a line of dialogue." />

**On Use** belongs to the item in the bag. A nearby object’s **On Use Item** gets first choice, for example when using a key at a locked door. **Shared events** still controls picking up or interacting with an item in the world.

Food and potions spend one unit on a successful custom path. Keep **Built-in effect** to use the normal action and its cost. Remove it to replace the action. Keys and miscellaneous items start with an empty graph. Use **Take item** if the key should disappear.

## Edit a spell graph

1. Open **Spells → Fireball → Details → On Cast · Graph**. Select **Damage area**. Click **Damage** or **Radius** to type a value.
2. With that card selected, choose **Frighten enemies**. Set **Turns** to 3 and **Radius** to 2. Both actions use the same point of impact.
3. Choose **Apply**. [Teach Fireball to the Traveller and aim it in the Crypt](#aim-a-spell). The two actions cost one cast.

<Screenshot file="on-cast.png" alt="Fireball deals seven damage in a radius of two, then frightens enemies for three turns." />

**Duplicate** makes an independent copy. **+ New** starts a spell with an empty **On Cast** graph. Select the entry card and click **Target** to cycle through **Immediate**, **Party member**, **Enemy** and **Map tile**. The library shows the actions available for that target. A spell needs a connected action to work.

<Screenshot file="cast-presets.png" alt="The On Cast entry card shows the Enemy target and arrows for browsing spell presets." />

To start from a preset, use the arrows and choose **Replace with preset**. This changes the draft’s target, actions, mana cost, minimum level and range. It keeps the spell’s name, art and ingredients. **Undo** restores the previous draft. The top **Cancel** button leaves the project unchanged.

For a conditional spell, connect **Has item** to the entry card. Choose a rune stone, connect **Yes** to **Heal target** and **No** to **Cancel**. Set the target to **Party member** before adding the heal. Click **Cancel** on the canvas to enter a reason. The item check alone leaves the rune in the bag. Add it under **Reagents** to consume it on success.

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

In the Tavern, face the Innkeeper near the fireplace and press **F**. His portrait comes from **Actors → Innkeeper → Rig → Character Creator**. To try a different look, stop Play, change his hair or clothing and apply the edit. His next question and every shop page will use the new portrait.

<Screenshot file="tavern-trade.png" alt="The Innkeeper’s portrait beside his question about a lantern for the Crypt." />

Choose **Yes** to see the lantern, its price and your gold. **Buy** spends eight gold and adds the lantern to the bag. **Leave** closes the offer without charging you. To hear the healing offer instead, choose **No** at the first question.

<Screenshot file="tavern-offer.png" alt="The Innkeeper offers a lantern for eight gold. The Traveller has 25 gold and can buy or leave." />

Choose **Actors → Innkeeper → Shared events** and click **Graph** beside **On Interact**. Select **Stock shop**, scroll to **Actions** in the Node library and add another **Stock shop** card. Pick a different item with the arrows on the right. Apply and talk to the innkeeper again. Both items now appear on the same shop page at their library prices. The example below adds Bread, Red potion and Blue vial to the original lantern. A shop shows up to eight items per page.

<Screenshot file="tavern-shop.png" alt="The Innkeeper’s portrait above a shop selling a lantern, bread and two potions." />

See the [graph reference](./behavior.md) for events, conditions and effects.

## Tune a definition with Rules

Select a library entry. Open **Rules** below **Map** and choose **Details**. The arrows at the bottom scroll the panel. **Done** returns to the usual inspector.

- **Actors** lets you filter the library by map. Set alignment, group size, gold and an item drop with a minimum and maximum count. Give a skill a name and a starting rank. Use the same name in a **Property test** with **Skill** selected. In Play, the Journal lists skills, conditions and recruits. Spend level-up points in the Bag.
- **Items** sets reach, named appearances and frame playback. Save the current art with **New appearance**, pick different artwork and save it under another name. Cycle with **Use appearance**. On a light source, choose lit and spent artwork. Light it, drop it on an empty floor and pick it up with **F**. The remaining fuel travels with that lamp. **Put out** saves the rest for later.
- **Spells** sets range and casting costs. Select each action in **On Cast** to set its damage, radius or duration. **Rules → Details** supplies map settings such as wall width, guardian and travel destination. Wind Gust pushes a dropped item one tile if the next tile is clear. **Fireball** damages nearby actors within sight of the impact. Try a barrier, dispel it, or summon a guardian. Blink needs open space. Ascend and Descend need a walkable landing on the adjacent storey. Pin a spell in the spellbook to use keys **1–8**. Empty slots leave the style shortcuts available.

## Grow and craft

To make a potion from two herbs, create an herb item. Select the potion, open **Rules → Details**, choose the herb under **Recipe ingredient** and set **Units needed** to 2. Choose a batch size and **By hand** or a station such as **Alchemy**. To require a station, place a prop, select it under Tiles and use **Rules → Fixture** to give it the matching station.

Give the herb a regrowth time in steps. For a renewable plant, set a fixture to **Resource**, select the herb and set the yield. Zero regrowth makes a one-time resource. For a **Crop plot**, also choose a seed, ripe artwork and whether harvesting returns the seed. In Play, press **F** to plant, walk until the crop ripens, then harvest with **F**. Open **Craft** with **C**. Face the required station before crafting. A failed recipe leaves every ingredient in the bag.

## Bake bread with starter supplies

The starter library has 11 actors, 70 items, 52 spells and 16 recipes. Give the Traveller two **Grain** under **Gear**. Put two props nearby. Under **Tiles → Rules → Fixture**, make both crafting stations. Set one to **Millstone** and the other to **Stove**. Use the mill to make two Flour, then face the stove and make a Loaf. The second Flour stays in your bag.

- **Move up** and **Move down** reorder items within a group. **Spell ingredient** groups reagents together and puts them first in the spell recipe picker.
- Under **Rules → Details**, set **Recipe availability** to **Local only** for a specialty. Select the matching station on the map and pick the result under **Local recipe**.
- Set **Growth days** for crops that should ripen with elapsed game time. Zero uses **Regrowth steps**. A bed advances game time by its configured rest hours. Set **Damage / yield** and **Maximum yield** on a resource or plot for a random amount in that range.
- Set **Animate** on a saved appearance to choose its playback. You can rename or remove the active appearance. Changing appearance updates placements that still use the previous artwork.

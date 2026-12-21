# First Light artwork

Choose **Style → Artwork → First Light** for the sheets here or **Classic** for the [original sheets](../README.md). Both sets use the same placement identities. All opaque pixels belong to the [49-color palette](../first-light.gpl). Alpha is binary.

| Sheet | Grid | Contents |
|---|---|---|
| [World](world.png) | 32 × 32 cells | 1,062 frames in the original world layout. Larger objects span multiple cells. |
| [Doors](doors.png) | 32 × 64 | Fourteen single-width doors in the order given by `DOORS` in [art.rs](../../src/editor/art.rs). The oak door has its own strip. |
| [Actors](actors.png) | 32 × 64 | 720 frames in the original NPC layout, including creatures, animals and effects. |
| [Items](items.png) | 32 × 32 | Ten columns. Starter item IDs 1 through 70 in order. |
| [Spells](spells.png) | 32 × 32 | Eight columns. Spell IDs 1 through 42, then 100 through 109. The last four cells are empty. |

The new characters, inventory and spells use indexed pixel drawings. The world combines custom pixel drawings with material-specific rules applied to the original grids. Water, river and border variants keep the source layouts. The uniform night tile is still a single flat color. Edit these PNGs directly. Keep the original frame positions and transparent margins.

## Approved reference strips

The tests compare every frame of these seven strips with the art used in the editor.

| Brush | File | Frame size | Frames |
|---|---|---|---|
| 171 Gray Plain | [Wall](wall.png) | 32 × 32 | 1 |
| 177 Gray Slab | [Floor](floor.png) | 32 × 32 | 1 |
| 105 Red Planks | [Ceiling and beams](ceiling.png) | 32 × 32 | 1 |
| 389 Oak Door | [Door](door.png) | 32 × 64 | 1 |
| 712 Chest | [Chest](chest.png) | 32 × 32 | 1 |
| 294 Wall Torch | [Torch](torch.png) | 32 × 32 | 4 |
| 737 Skeleton | [Skeleton](skeleton.png) | 32 × 64 | 12 |

## Animation

Frames run left to right. The torch holder stays fixed below the top 12 rows. Flame shapes change every 160 ms. The light's Flicker checkbox controls light intensity independently of the flame artwork.

The skeleton's original 12 indices remain addressable. The poses were made by articulating the approved sprite around the neck, shoulders, elbows, pelvis, knees and ankles. The editor uses these zero-based frame sequences in [art.rs](../../src/editor/art.rs).

| Clip | Frame sequence | Milliseconds per frame | Playback |
|---|---|---|---|
| Idle | 0, 2, 4, 2 | 320 | Back and forth |
| Walk | 0, 1, 2, 3 | 160 | Loop |
| Attack | 5, 6, 7, 8 | 160 | Loop in the inspector |
| Cast | 4, 5, 6, 4 | 160 | Loop in the inspector |
| Hurt | 4 | 240 | Single pose |
| Fall | 9, 10, 11 | 200 | Hold the last frame |

Shared poses appear once in the frame picker. Editing one updates each clip that uses it. Previewing a clip affects the selected instance in the editor. Play chooses clips as actors move, attack, cast and take damage. Sixteen-frame humanoids use a dedicated cast at indices 8 through 11.

The original sheets supply the front view. The [pixel drawing routines](../../src/editor/direction/rig.rs) produce the other seven angles on demand, using the same 49 inks and a shared ground line. The [artwork guide](../../docs/how-to/artwork.md) describes row order and hand positions. Complete sprites include painted weapons. The optional [humanoid](../../src/editor/direction/rig/human.rs) uses the Sword Fighter grip template and draws equipment separately. See [the guide](../../docs/how-to/libraries.md#equip-a-humanoid).

[Character Creator](../../docs/how-to/libraries.md#character-creator) draws each [portrait and head](../../src/editor/direction/rig/identity.rs) with separate native pixel patterns. The costume uses the same skin, hair, fabric and leather ramps. Use `cargo test --locked --lib render_creator -- --ignored` to compare the eight portraits with their game sprites in `target/character-lineup.png`.

## Original seven-strip generation

The wall, torch base pose, chest and skeleton base pose are the [approved trial](../trials/light-01/README.md). The three new textures were made with built-in imagegen, using enlarged original tiles, the [palette swatches](../trials/light-01/palette.png) and the approved wall or chest. The output was sampled on the target grid and each pixel mapped to the closest shared RGB color with channel weights 3, 4 and 2. The prompts follow.

### Floor

Use case: precise-object-edit. Image 1 is the edit target, a nearest-neighbor enlargement of our 16 pixel original Eldiron First Light tile. Image 2 is the shared game palette, only a color guide. Redraw the first image at higher pixel resolution in the same restrained retro game style. Image 3 is an approved style reference. A top-down 32x32 logical pixel repeating texture of worn gray stone floor slabs, completely opaque square, seamless horizontal and vertical repeat. Preserve the scale and composition in Image 1: two staggered courses of large, long rectangular flagstones. In top half a single full broad rectangular slab with edge joint to right. In bottom half that joint offset sideways, a slab continuing across the horizontal wrap. Thin charcoal and dusty purple recessed seams, pale silver chipped edges, broad flat medium silver gray surfaces, subtle wear and a few shallow nicks. Cool gray with muted warm taupe undertones. Use broad restrained pixel clusters. Ground surface, orthographic and evenly lit, no wall, cobbles, rubble, grass, debris, objects, ground shadow or perspective. Image 3 is our stone wall as a material style reference. These floor slabs are much larger, flatter and more subtle. Hard square pixel steps, uncluttered, all colors from the shared palette, no gradient or smoothing. Output one unlit game texture enlarged using nearest neighbor. No swatches, grid, lettering, UI, margins, multiple designs or text.

### Ceiling

Use case: precise-object-edit. Image 1 is the edit target, a nearest-neighbor enlargement of our 16 pixel original Eldiron First Light tile. Image 2 is the shared game palette, only a color guide. Redraw the first image at higher pixel resolution in the same restrained retro game style. Image 3 is an approved style reference. A square seamless repeating texture of dark red oak ceiling boards, flat orthographic view, 32x32 logical pixels. Thin charcoal seams dividing exactly FOUR parallel vertical reddish-brown rough hewn planks running in straight continuous lines from top to bottom. Subtle age in short long-grain stepped clusters, irregular narrow highlights and sparse small knots. Mahogany, burnt red wood, dark umber and charcoal shadows, some warm medium chestnut accents. Restrained shading. Top and bottom repeat directly into one another without horizontal breaks. Keep the palette dark enough for a cellar ceiling. Opaque full bleed edge to edge. No crossbars, no hardware, no beams, no horizontal lines or end seams, no border, no depth or perspective, no directional light. Image 3 is a reference for pixel clustering and wood material only. Hard square pixel steps, uncluttered, all colors from the shared palette, no gradient or smoothing. Output one unlit game texture enlarged using nearest neighbor. No swatches, grid, lettering, UI, margins, multiple designs or text.

### Door

Use case: precise-object-edit. Image 1 is the edit target, a nearest-neighbor enlargement of our 16 pixel original Eldiron First Light tile. Image 2 is the shared game palette, only a color guide. Redraw the first image at higher pixel resolution in the same restrained retro game style. Image 3 is an approved style reference. One closed medieval oak plank door surface, straight-on front elevation. Tall 1:2 vertical rectangle for a 32 by 64 logical pixel texture. Completely opaque full bleed edge to edge, entire image filled by rectangular flat door leaf, its edges flush to canvas. Four or five strong honey oak vertical planks with angular wood grain, warm brown and caramel edge highlights. Two dark iron horizontal hinge straps with bright gray rivets, crossing full width at 25 and 80 percent height. Small golden brass ring pull on dark circular iron plate at the RIGHT, halfway up, where the original yellow handle is. Thin charcoal outer outline. Keep shapes compact and readable, using iron and wood like Image 3. NO arch, surrounding frame, door jamb, gaps, stonework, scene or background. Square top corners, straight vertical sides, bottom edge flush with canvas. No perspective. Hard square pixel steps, uncluttered, all colors from the shared palette, no gradient or smoothing. Output one unlit game texture enlarged using nearest neighbor. No swatches, grid, lettering, UI, margins, multiple designs or text.

# Eldiron: First Light changelog

## Unreleased

- The website’s Ultimate RPG Creator link now uses its blue Moongate icon.

- [Edit the On Cast graph](docs/how-to/libraries.md#edit-a-spell-graph) for all 52 spells, start with an empty graph or use a shared RPGCore preset. Select a target and combine actions with editable parameters.
- [Script items in the bag](docs/how-to/libraries.md#script-an-item) with On Use. Keep or replace the built-in action. Cancel rolls back the path, and a successful use or cast pays once.

## 0.3.3 · 2026-12-21

- The [animated rigging demo](https://eldiron.com/#characters) shows six equipment sets on eight characters. The homepage follows the Innkeeper from character creation into dialogue and trade. Screenshot captions link to the corresponding guides.
- [Dialogue and shops](docs/how-to/behavior.md#dialogue-portraits) now show the speaker’s portrait and name. The starter Innkeeper uses his Character Creator preset. Single-item offers show the item, price and available gold before purchase.
- [Character Creator](docs/how-to/libraries.md#character-creator) adds eight starting looks, matching portraits and animated sprites for heroes and NPCs. Edit faces, hair, clothing and dyes, try equipment and save your own project presets.
- All 87 First Light characters, monsters and animals have eight views. Choose one, four or eight per brush and turn individual actors on the map. Walking, combat and spellcasting use the available poses in Play.
- [Edit a single pose or a whole character sheet](docs/how-to/artwork.md#preview-character-poses). Set the main and off hand positions, angles and drawing order per pose.
- [Equip heroes, companions and NPCs](docs/how-to/libraries.md#equip-a-humanoid) with visible weapons, shields, clothing and armor. Preview the humanoid in **Actors → Rig**. A shield, body armor and head covering can now protect the same character.

## 0.3.2 · 2026-12-20

- Build [arches and straight lintels](docs/how-to/floors.md#openings) on a bare floor, in a wall or around an existing door. Choose a width of one to three tiles and set the facing and stone tiles in **Floors → Building**.
- Leave the passage open or fit it with a door. Wide doors have two leaves that share a lock, events and a map link. Narrowing the passage restores the side walls.
- The Crypt entrance at (0, −4) now spans three tiles. Its stone courses line up with the wall, with individual wedge stones around the curve and a keystone at the top. [See the entrance in the editor](docs/static/img/openings.png).

## 0.3.1 · 2026-12-20

- Fixed copying and pasting text and artwork on Linux under Wayland. X11 remains supported.
- Moved the website and update feeds to eldiron.com. Windows and portable Linux users on 0.3.0 or earlier need to [download a newer build once](docs/how-to/updates.md) to resume automatic updates.

## 0.3.0 · 2026-12-20

[News for 0.3](docs/news/2026-12-20-first-light-0-3.md)

- Choose first person, 2.5D top down or isometric for the game, with an override for each map. The viewport buttons preview all three without changing the saved settings.
- Overhead views automatically hide ceilings and cut away walls that obscure the player.
- Set blocking per tile across the project. An individual object can override the setting through its events.

## 0.2.1 · 2026-12-20

[News for 0.2.1](docs/news/2026-12-20-first-light-0-2-1.md)

- Start with the starter world or a blank map. [The Brass Seal](docs/how-to/brass-seal.md) walks through building a small adventure from scratch.
- Play in the editor or full screen, starting at the camera or the saved arrival point.
- Set default ceilings per map and paint individual rooms with different materials, beams, heights and skylights. The Crypt gained a stone ceiling.
- Added text selection and multiline dialogue editing. Fixed copied event prompts, dialogue dismissal and the Save panel for new projects on Mac.

## 0.2.0 · 2026-12-20

[News for 0.2](docs/news/2026-12-19-first-light-0-2.md)

- Added actor, item and spell libraries, a separate graph for each event and party play.
- Switch between Classic and higher-resolution First Light artwork. Replace individual frames in either set.
- Resize the plan in **Plan + 3D**. Choose building materials per entrance and separate tiles for fence posts and boards.
- Added [starter plans](docs/how-to/authoring.md) and the editor tools to rebuild the starter world.

## 0.1.2 · 2026-12-19

- Fixed the disabled **Check for Updates…** command on macOS. Press **⌘U** to check manually.

## 0.1.1 · 2026-12-19

- Added native Mac menus and signed, notarized builds for Apple silicon and Intel Macs.
- Fixed pasting a palette name or URL into the Lospec search field through the Edit menu.

## 0.1.0 · 2026-12-19

[News for the first desktop builds](docs/news/2026-12-19-first-desktop-builds.md)

- First Windows and Linux previews with the plan and first-person editor, desktop menus and signed updates. The Debian package uses APT.

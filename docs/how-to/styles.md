---
title: Creating a visual style
sidebar_label: Styles and palettes
description: Combine rendering techniques, palettes, Color FX, Lospec colors and output dithering.
---

[Compare the five styles](/#styles) on the same room. In **3D**, **Plan + 3D** or **Play**, keys **1–5** preview First Light, Classic, Gothic, Storybook and Woodcut.

<Screenshot file="style-inspector.png" alt="The Style inspector alongside a live preview of the Crypt." />

## Make a working copy

Open **Style** beside Brushes. Browse with the top arrows. Choose **Duplicate**, click the name and type a new one. Editing a factory preset also makes a copy automatically.

Under **Rendering**, switch techniques and try the ink swatches. Use **Atmosphere** for lighting and fog. Each technique remembers its settings. Click a number beside a Rendering or Atmosphere slider to type an exact value.

Select a rendering ink or a Color FX tint and click **Hex**. Type six hexadecimal digits, with or without the leading `#`, then press **Enter**. For example, the [starter tavern](./authoring.md) uses ambient `#FFE2C9` and fog `#9B6244`. Choose **Apply** to keep your changes.

## Choose where to apply color

At the top of **Artwork**, choose the [project art set](./artwork.md). This choice applies to all maps, including ones with their own rendering style.

- **Artwork** changes the source colors before lighting. Try **Steam Lords** or choose **Original** to keep automatic mapping off. For a brush-specific rule, pick a pixel on the left and a replacement swatch below it. Check the result on the right. The rule covers every frame of that brush.
- **Color FX** grades the scene. Try **Dusk** and adjust **Strength**, then experiment with **Tone**, **Tint** and **FX**. **Neutral** bypasses grading.
- **Output** limits colors after lighting. Try **PICO-8**, **Bayer 4 × 4** and **Pixel size 2**. At **Strength 100**, the 3D image uses only the chosen colors. Lower Strength blends the original back in. **Amount** controls dithering and **Pixel size** scales the pattern.

Plan and map thumbnails show artwork mapping and grading. Output and dithering affect the 3D scene only. [Copying a frame](./artwork.md) always gives you the original pixels.

## Import a palette

Choose **Lospec** in Artwork or Output. Enter a palette name such as `ENDESGA 32`, a partial name, slug or palette-list link. Click **Find** and choose a result. Imports support up to 256 colors. Once you apply and save, the project keeps the swatches and credit for reuse offline.

## Keep or discard changes

Hold **Compare** to check the original. **Cancel** or **Escape** discards the draft. **Reset** clears the selected style’s rendering settings, palette, grade and recolors in the draft.

**Apply** saves the style library. It assigns the style to the current map when editing through Map or when the map has an override. Otherwise it changes the project default, including [maps that inherit it](./maps.md). Save the project to keep the changes.

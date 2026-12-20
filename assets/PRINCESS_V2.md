# Princess V2 art review

The user-supplied `crownwind_princess_approved_concept.png` is the visual source.
The 32×48 master redraws the full-body silhouette with pixel polygons and
clusters. Coordinates start at the upper left. The sole ends at row 43 and
the foot anchor is (16, 44), matching the prince. The braid reads as a short
alternating gold cluster at native scale. The near eye and ribbon use separate
turquoise accents. Gold trim is reduced to a few stitches along the skirt.

The 128×96 portrait isolates the bust from the approved concept, reduces it
to a dither-free 38-color palette and places it on a transparent canvas.
This keeps the reference's face, hair, flower and ribbon placement intact.
The 768×435 comparison includes the concept, both gameplay characters at
4× nearest-neighbor and the portrait at 3×.

## Regeneration

Use Python 3 with the installed Pillow 12.3.0. Pass the approved image
wherever it is stored. The script reads the reference and existing prince
atlas and writes only the three V2 PNGs.

```sh
python3 -B crates/asset_pipeline/tools/draw_princess_v2.py /path/to/crownwind_princess_approved_concept.png
python3 -B crates/asset_pipeline/tools/draw_princess_v2.py /path/to/crownwind_princess_approved_concept.png --check
```

The byte comparison passed. ImageMagick verified dimensions and alpha.
The 32×48 artwork is a single approval pose. Fine braid links and flower
petals are most legible in the portrait. The workflow does not need an
animation manifest until animation authoring begins.

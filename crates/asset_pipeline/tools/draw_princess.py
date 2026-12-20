"""Draw the original Crownwind princess and verify her raster deliverables."""
import argparse
import json

from draw_prince import FONT, IDLE, RGBA, ROOT, frame
from draw_windwood import Canvas

INK, UMBER, AMBER, GOLD, LIGHT = ("292334", "624039", "98633e", "d49b51", "f4cf83")
SKIN, SHADE, BLUSH = "f2c8a0", "ce896c", "b96d66"
LINEN, FOLD, ROSE, PINK, WINE = "f6e8cf", "dbb9ad", "cb8999", "e9abb3", "864f68"
JADE = "527277"
PIVOT = (16, 44)


def master(pose):
    """Reuse one face and bodice over hand-directed hair, sleeves and skirt."""
    breath, sweep, lock, hem, step, hand = pose
    sprite = Canvas(32, 48)
    poly, box = sprite.poly, sprite.box

    # Boots occupy the two rows immediately above the feet anchor.
    back_rise = int(step < 0)
    front_rise = int(step > 0)
    box(12-step, 40-back_rise, 4, 4, INK)
    box(17+step, 40-front_rise, 4, 4, INK)
    box(13-step, 41-back_rise, 2, 2, WINE)
    box(18+step, 41-front_rise, 2, 2, UMBER)
    # Rear hair splays behind her left shoulder, leaving the face fixed.
    tip = 9 - sweep
    poly([(12,9),(17,13),(15,24),(tip+5,30),(tip,33-sweep),
          (tip+1,30-sweep),(tip-2,31-sweep),(tip-1,27-sweep),(8,19)], INK)
    poly([(12,11),(16,14),(14,24),(tip+4,29),(tip,31-sweep),
          (tip+2,27-sweep),(tip-1,29-sweep),(9,20)], AMBER)
    poly([(11,14),(13,15),(11,22),(tip+1,28-sweep),
          (tip,27-sweep),(9,20)], GOLD)

    # Full skirt, overlapping rose panel and a thin embroidered band.
    poly([(13,25),(19,25),(21,32),(24+hem,40),(22+hem,42),
          (10,42),(7+hem,40),(11,29)], INK)
    poly([(13,26),(19,26),(20,33),(23+hem,40),(21+hem,41),
          (10,41),(8+hem,40),(12,29)], FOLD)
    poly([(15,26),(19,26),(19,34),(22+hem,40),(17,41),
          (14,40),(14,34)], LINEN)
    poly([(13,26),(17,27),(16,33),(12,40),(9+hem,40),(11,34)], ROSE)
    poly([(13,30),(15,28),(14,34),(11,39),(10,39)], PINK)
    box(11+hem,39,2,1,AMBER)
    box(17,39,3,1,GOLD)
    box(21+hem,40,1,1,GOLD)
    # Far sleeve, wrist and near sleeve respond independently of the hem.
    poly([(19,18),(22,19),(23,23),(22,27),(20,27),(20,22)], INK)
    box(21,21,1,4,ROSE)
    box(21,25,1,2,SHADE)
    def upper(points, color):
        poly([(x, y+breath) for x,y in points], color)

    upper([(13,17),(18,16),(21,19),(20,24),(19,28),(13,28),(11,22)], INK)
    upper([(13,18),(18,17),(20,19),(19,24),(18,26),(14,26),(12,22)], ROSE)
    upper([(15,18),(19,18),(19,22),(17,25),(15,24),(14,21)], LINEN)
    box(15,25+breath,4,1,GOLD)
    box(17,24+breath,1,1,LIGHT)
    poly([(12,18+breath),(14,20+breath),(13,23),(hand+2,25),
          (hand+2,28),(hand,28),(10,24),(10,20)], INK)
    poly([(12,19+breath),(13,21),(12,23),(hand+1,25),
          (hand+1,27),(hand,27),(11,24),(11,20)], PINK)
    box(hand,26,2,1,SKIN)
    # Profile, cheek, circlet and the front lock crossing the near shoulder.
    upper([(11,6),(14,4),(19,4),(22,7),(22,10),(24,12),(22,13),
           (22,16),(19,18),(19,20),(15,20),(14,17),(11,16),(9,12),(9,9)], INK)
    upper([(13,7),(17,5),(20,6),(21,9),(21,11),(23,12),(21,13),
           (21,15),(19,17),(18,19),(16,18),(15,16),(12,15),(11,11)], SKIN)
    upper([(14,11),(16,11),(16,14),(19,16),(21,15),(19,17),
           (18,19),(16,18),(15,16),(12,15)], SHADE)
    upper([(10,9),(11,7),(14,5),(19,5),(21,7),(21,9),(18,8),
           (16,10),(14,11),(13,15),(11,17),(10-lock,21),
           (9-lock,20),(10,16),(10,13)], AMBER)
    upper([(10,10),(12,7),(16,5),(19,6),(20,7),(17,7),(15,9),
           (13,10),(12,14),(10-lock,19),(10,14)], GOLD)
    box(14,7+breath,3,1,LIGHT)
    box(17,7+breath,4,1,UMBER)
    box(17,6+breath,3,1,LIGHT)
    box(19,5+breath,1,1,JADE)
    box(18,10+breath,3,1,UMBER)
    box(19,11+breath,2,1,INK)
    box(19,12+breath,1,1,JADE)
    box(17,13+breath,2,1,BLUSH)
    box(20,14+breath,2,1,BLUSH)
    box(14,15+breath,1,1,LIGHT)
    if hand >= 18:
        box(19,9+breath,2,1,UMBER)
        box(18,10+breath,1,1,SKIN)
        box(21,14+breath,1,2,UMBER)
    return sprite


MASTER = (0, 0, 0, 0, 0, 14)


def portrait():
    """Native 96 px portrait, with the sprite's swept part and circlet."""
    art = Canvas(96, 96)
    p, b = art.poly, art.box
    p([(18,25),(26,12),(41,7),(61,8),(72,17),(76,36),(70,54),
       (77,72),(87,86),(84,93),(9,93),(8,85),(14,74),(11,57)],INK)
    p([(20,26),(29,14),(42,9),(60,10),(71,18),(74,36),(67,55),
       (74,73),(83,88),(11,89),(18,73),(14,58)],AMBER)
    p([(23,22),(32,13),(49,9),(44,17),(30,30),(24,54),(20,73),
       (14,84),(16,71),(16,52)],GOLD)
    p([(31,31),(34,52),(28,73),(22,78),(24,62),(24,43)],UMBER)
    p([(23,78),(40,70),(62,70),(78,79),(85,92),(10,92)],INK)
    p([(23,80),(40,72),(62,72),(77,80),(82,91),(13,91)],ROSE)
    p([(25,80),(34,76),(37,85),(31,92),(18,92)],PINK)
    p([(64,74),(76,81),(80,91),(68,91),(65,87)],WINE)
    p([(41,60),(59,57),(61,72),(67,76),(56,87),(47,90),
       (35,79),(43,72)],SHADE)
    p([(47,64),(58,61),(58,74),(64,77),(55,84),(47,85),
       (40,78),(46,73)],SKIN)
    p([(36,77),(44,84),(50,88),(58,85),(65,78),(69,82),
       (60,91),(53,94),(46,94),(32,83)],LINEN)
    b(49,89,3,3,GOLD)
    # Outline and shaded planes on the face.
    p([(33,27),(47,16),(62,17),(71,27),(73,39),(79,52),(75,56),
       (74,64),(68,72),(57,74),(44,68),(34,56),(29,45)],INK)
    p([(34,28),(47,18),(62,19),(69,28),(71,40),(77,52),(73,55),
       (72,64),(67,70),(57,72),(45,66),(36,55),(31,45)],SKIN)
    p([(33,34),(40,28),(43,36),(38,47),(43,57),(55,66),
       (67,68),(72,64),(67,70),(57,72),(44,66),(36,55),(31,45)],SHADE)
    p([(53,31),(63,29),(68,34),(66,42),(69,52),(63,53),
       (59,48),(54,47),(50,40)],"f7d8ad")
    p([(66,48),(71,45),(76,52),(71,54),(67,53)],"f7d8ad")
    b(70,53,4,1,BLUSH)
    p([(46,40),(50,37),(57,37),(59,39),(53,39),(48,41)],UMBER)
    p([(62,37),(65,35),(69,36),(70,38),(65,37)],UMBER)
    p([(46,44),(50,42),(57,42),(60,44),(56,46),(50,46)],LINEN)
    b(51,43,5,3,JADE)
    b(53,43,3,3,INK)
    b(51,43,1,1,"ffffff")
    b(49,42,8,1,INK)
    b(64,41,6,1,INK)
    b(66,42,3,2,JADE)
    b(68,42,2,1,INK)
    p([(46,51),(51,49),(57,50),(55,53),(49,54)],"dfa086")
    p([(60,61),(64,58),(67,59),(71,58),(72,60),(68,63),(64,63)],BLUSH)
    b(64,60,6,1,UMBER)
    b(65,62,4,1,"efaf98")
    # Sweep of the front locks overlaps the temple and ivory neckline.
    p([(22,28),(30,16),(44,10),(58,10),(69,16),(73,27),(69,30),
       (61,26),(56,27),(49,32),(42,36),(39,48),(35,59),(32,72),
       (22,84),(23,74),(26,65),(24,56),(26,43),(21,38)],UMBER)
    p([(23,28),(31,17),(44,11),(58,11),(68,17),(71,25),(68,27),
       (61,24),(55,25),(47,31),(40,35),(37,48),(33,58),
       (31,70),(25,78),(28,67),(26,56),(28,42),(23,37)],GOLD)
    p([(26,26),(33,18),(44,13),(55,12),(52,16),(43,18),(36,23),
       (30,34),(29,45),(26,40)],LIGHT)
    p([(35,32),(45,27),(51,24),(44,30),(38,35),(35,51),
       (30,58),(31,48)],AMBER)
    p([(37,25),(46,20),(54,18),(62,17),(70,21),(71,24),
       (62,21),(55,22),(47,24),(38,28)],UMBER)
    p([(37,24),(47,19),(55,17),(61,16),(68,19),(68,21),
       (61,18),(55,19),(47,21),(38,26)],LIGHT)
    p([(56,18),(60,14),(63,17),(61,21),(58,21)],GOLD)
    b(59,16,2,3,JADE)
    b(59,16,1,1,LINEN)
    b(37,55,2,4,GOLD)
    b(37,58,2,2,LINEN)
    return art


# Upper body, rear hair, front lock, hem, stride and near hand move out of phase.
CLIPS = {
    "idle": [MASTER, (0,1,0,0,0,14), (-1,1,1,1,0,15), (0,0,1,0,0,15)],
    "wind_idle": [(0,2,1,0,0,14), (-1,4,2,0,0,14),
                  (-1,5,3,2,0,15), (0,3,2,1,0,15)],
    "walk": [(0,2,1,1,3,16), (1,2,0,0,0,15),
             (0,1,0,-1,-2,12), (-1,1,1,1,1,13)],
    "reaction": [(-1,4,1,0,0,20), (0,2,2,1,0,18)],
}

GLYPHS = FONT | {
    "C":"111/100/100/100/111", "K":"101/110/100/110/101", "O":"111/101/101/101/111",
    "S":"111/100/111/001/111", "T":"111/010/010/010/010", "W":"10001/10001/10101/11011/10001",
    " ":"00/00/00/00/00",
}


def label(canvas, x, y, title):
    for char in title:
        glyph = GLYPHS[char].split("/")
        for row, scan in enumerate(glyph):
            for col, pixel in enumerate(scan):
                if pixel == "1":
                    canvas.box(x+col*2, y+row*2, 2, 2, INK)
        x += 2*(len(glyph[0])+1)


def scale(canvas, factor):
    enlarged = Canvas(canvas.width * factor, canvas.height * factor)
    enlarged.rows = [[pixel for pixel in row for _ in range(factor)]
                     for row in canvas.rows for _ in range(factor)]
    return enlarged


def showcase(groups, bust):
    sheet = Canvas(592, 448)
    sheet.box(0,0,592,448,"ded3c8")
    for row,(title, cells) in enumerate(groups.items()):
        y = 12 + row*108
        label(sheet, 12, y, title.upper().replace("_", " "))
        for col, cell in enumerate(cells):
            x = 12 + col*70
            sheet.box(x,y+13,64,90,"ede5d9")
            # Crop only the bottom padding from each 2× preview cell.
            view = scale(cell,2)
            view.rows = view.rows[:88]
            sheet.paste(view,x,y+13)
    label(sheet, 310,12,"PORTRAIT")
    sheet.box(310,28,270,230,"ede5d9")
    sheet.paste(scale(bust,2),349,47)
    label(sheet, 310,274,"MASTER")
    label(sheet, 461,274,"PRINCE")
    sheet.box(310,291,270,145,"ede5d9")
    prince = Canvas(32,48)
    prince.rows = [[RGBA[c] for c in row] for row in frame(IDLE[0])]
    sheet.paste(scale(groups["idle"][0],3),321,291)
    sheet.paste(scale(prince,3),452,291)
    return sheet


def render():
    groups = {name: [master(pose) for pose in poses] for name, poses in CLIPS.items()}
    frames = [cell for cells in groups.values() for cell in cells]
    assert len(frames) == len({cell.encode() for cell in frames}) == 14
    manifest = json.loads((ROOT / "content/characters/princess_debug.json").read_text())
    assert (manifest["frame_width"], manifest["frame_height"]) == (32,48)
    assert manifest["pivot"] == dict(zip(("x","y"), PIVOT))
    assert list(groups) == list(manifest["animations"])
    atlas = Canvas(32*len(frames),48)
    offset = 0
    for name, cells in groups.items():
        assert manifest["animations"][name]["frames"] == list(range(offset,offset+len(cells)))
        for cell in cells:
            assert all(not px[3] for row in cell.rows[PIVOT[1]:] for px in row)
            assert any(px[3] for px in cell.rows[PIVOT[1]-1])
            assert not any(row[0][3] or row[-1][3] for row in cell.rows)
            atlas.paste(cell,offset*32,0)
            offset += 1
    bust = portrait()
    return {"characters/princess_debug.png": atlas, "characters/princess_portrait.png": bust,
            "previews/princess_preview.png": showcase(groups, bust)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="verify committed PNG bytes")
    args = parser.parse_args()
    for name, canvas in render().items():
        path = ROOT / "assets" / name
        pixels = canvas.encode()
        if args.check:
            if not path.is_file() or path.read_bytes() != pixels:
                raise SystemExit(f"Stale or missing: {path}")
        else:
            path.write_bytes(pixels)


if __name__ == "__main__":
    main()

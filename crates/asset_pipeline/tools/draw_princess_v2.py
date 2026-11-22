"""Draw the approved Princess V2 master and compose a reference-based portrait."""
import argparse
import io
from collections import deque

from PIL import Image, ImageDraw

from draw_prince import ROOT
from draw_windwood import Canvas

INK, DEEP, BROWN, GOLD, SUN = ("30202b", "654035", "9f623a", "da9b50", "f7ca79")
SKIN, SHADE = "f8c294", "d9906b"
PLUM, ROSE, PINK, IVORY = "784553", "ae666c", "db9697", "f5dbb8"
TEAL, AQUA = "31565c", "72b8b8"


def master():
    art = Canvas(32, 48)
    p, b = art.poly, art.box
    # Shoes and a tapered overskirt, with the soles ending above y=44.
    b(11,40,6,4,INK)
    b(20,40,5,4,INK)
    b(12,41,4,2,DEEP)
    b(21,41,3,2,DEEP)
    p([(16,22),(23,23),(24,29),(25,36),(27,41),(24,42),
       (9,42),(7,40),(11,35),(13,27)],INK)
    p([(17,23),(22,24),(23,29),(24,36),(26,41),(10,41),
       (8,40),(12,35),(14,27)],ROSE)
    p([(18,26),(22,26),(23,35),(25,40),(13,40),(16,35)],PINK)
    p([(20,26),(22,26),(22,33),(24,39),(25,40),(21,40),(20,36)],IVORY)
    p([(15,24),(17,26),(14,33),(11,37),(9,41),(7,41),(9,36),(12,31)],PLUM)
    p([(15,25),(14,29),(10,31),(7,31),(6,34),(4,36),(4,33),(6,30),
       (10,29),(12,26)],INK)
    p([(14,26),(13,29),(9,30),(6,32),(5,34),(6,31),(8,30),(12,28)],PLUM)
    for x,y in [(11,39),(13,38),(15,39),(17,38),(19,39),(22,37)]:
        b(x,y,1,1,IVORY)
    b(12,40,10,1,"e8b779")
    # A wave of hair behind her shoulders, with dark channels between locks.
    p([(15,7),(21,8),(20,15),(17,18),(17,23),(14,29),(10,30),
       (8,28),(6,28),(6,26),(4,25),(4,22),(6,19),(9,19),
       (9,16),(12,13),(12,9)],INK)
    p([(15,8),(20,9),(19,15),(16,18),(16,24),(13,28),(10,29),
       (9,26),(7,27),(6,25),(5,24),(6,21),(10,20),(10,17),(13,13)],BROWN)
    p([(14,11),(16,9),(15,16),(13,19),(13,22),(10,24),(10,27),
       (8,25),(9,22),(11,20),(11,17)],GOLD)
    p([(13,14),(15,13),(13,18),(12,22),(10,24),(9,24),
       (10,22),(11,20),(11,17)],SUN)
    b(6,22,2,1,SUN)
    b(5,23,1,2,GOLD)
    # Bodice, ivory neckline and puff sleeve.
    p([(18,15),(22,15),(22,17),(24,18),(25,21),(24,25),
       (20,26),(17,25),(15,28),(12,28),(12,25),(14,21),(14,18)],INK)
    p([(18,15),(21,15),(21,17),(23,18),(22,20),(17,19),(15,19)],SKIN)
    p([(20,19),(23,19),(24,21),(23,24),(18,24),(18,21)],ROSE)
    b(19,19,4,1,IVORY)
    b(20,21,1,2,PINK)
    b(17,24,6,1,GOLD)
    b(22,23,1,1,SUN)
    p([(15,19),(17,19),(19,21),(18,23),(16,23),(16,26),
       (14,27),(13,26),(15,22),(14,21)],IVORY)
    b(15,20,2,1,PINK)
    b(15,22,2,1,SHADE)
    b(14,26,2,1,SKIN)
    # The face and side-swept fringe are drawn for the approved silhouette.
    p([(14,7),(16,5),(20,4),(23,5),(25,7),(26,10),(25,12),
       (26,13),(24,14),(24,16),(22,18),(18,17),(15,15),(13,12)],INK)
    p([(18,8),(22,6),(24,8),(24,11),(25,13),(23,14),(23,16),
       (21,17),(18,16),(16,13)],SKIN)
    b(18,14,2,2,SHADE)
    b(22,15,1,1,ROSE)
    b(21,9,3,1,BROWN)
    b(21,10,3,1,INK)
    b(22,11,2,1,TEAL)
    b(22,11,1,1,AQUA)
    b(21,13,2,1,"e5a088")
    p([(14,8),(17,6),(20,5),(23,6),(24,7),(22,7),(19,9),
       (17,12),(16,16),(14,16),(14,12)],GOLD)
    p([(17,7),(20,5),(23,6),(20,7),(18,9),(16,10)],SUN)
    # Tiny stair-stepped braid, teal ribbon tails and a flower over the braid.
    for x,y in [(15,8),(14,9),(15,10),(14,11),(14,12)]:
        b(x,y,2,1,BROWN)
        b(x,y,1,1,GOLD)
    p([(14,10),(16,11),(14,14),(12,15),(11,17),(10,17),
       (11,14),(9,15),(8,14),(11,12)],INK)
    p([(14,11),(15,11),(13,14),(11,16),(11,15),(12,13),(9,14),(10,13)],TEAL)
    b(11,13,2,1,AQUA)
    b(12,8,3,4,INK)
    b(11,9,5,2,INK)
    b(13,8,1,4,"eda8b2")
    b(12,9,3,2,"f4c1c1")
    b(13,9,1,1,SUN)
    return art


def portrait(reference):
    # Isolate the approved bust and remove connected paper in its upper field.
    # Keep the original painted facial planes and ornament placement.
    crop = reference.crop((610, 6, 1235, 325)).convert("RGBA")
    crop = crop.resize((124, 66), Image.Resampling.LANCZOS)
    rgb = crop.copy()
    work = deque((x,y) for x in range(124) for y in (0,65))
    work.extend((x,y) for y in range(66) for x in (0,123))
    seen = set()
    while work:
        x,y = work.popleft()
        if not (0 <= x < 124 and 0 <= y < 66) or (x,y) in seen:
            continue
        seen.add((x,y))
        r,g,b,_ = rgb.getpixel((x,y))
        if r >= 224 and g >= 208 and b >= 186 and r-b <= 55:
            crop.putpixel((x,y),(0,0,0,0))
            work.extend(((x-1,y),(x+1,y),(x,y-1),(x,y+1)))
    limited = crop.convert("RGB").quantize(colors=38, dither=Image.Dither.NONE).convert("RGBA")
    limited.putalpha(crop.getchannel("A"))
    result = Image.new("RGBA",(128,96))
    result.paste(limited,(2,25))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", help="path to the user-approved 1536×338 concept")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    reference = Image.open(args.reference).convert("RGB")
    if reference.size != (1536,338):
        parser.error("expected the 1536×338 approved concept")
    sprite = Image.frombytes("RGBA",(32,48),b"".join(px for row in master().rows for px in row))
    assert sprite.getbbox()[3] == 44
    bust = portrait(reference)
    prince = Image.open(ROOT/"assets/characters/prince_debug.png").crop((0,0,32,48)).convert("RGBA")
    comparison = Image.new("RGB",(768,435),"#e8d9c8")
    comparison.paste(reference.resize((744,164),Image.Resampling.LANCZOS),(12,29))
    draw = ImageDraw.Draw(comparison)
    draw.text((12,10),"APPROVED CONCEPT",fill=INK_COLOR)
    for x,title,image,zoom in [(20,"V2 MASTER",sprite,4),(180,"PRINCE",prince,4),
                               (350,"V2 PORTRAIT",bust,3)]:
        draw.text((x,204),title,fill=INK_COLOR)
        enlarged = image.resize((image.width*zoom,image.height*zoom),Image.Resampling.NEAREST)
        comparison.paste(enlarged,(x,221 if zoom == 4 else 141),enlarged)
    for name,image in [("characters/princess_v2_master.png",sprite),
                       ("characters/princess_v2_portrait.png",bust),
                       ("previews/princess_v2_comparison.png",comparison)]:
        path = ROOT/"assets"/name
        data = io.BytesIO()
        image.save(data,format="PNG")
        if args.check:
            if path.read_bytes() != data.getvalue():
                raise SystemExit(f"Stale output: {path}")
        else:
            path.write_bytes(data.getvalue())


INK_COLOR = "#" + INK

if __name__ == "__main__":
    main()

"""Produce static Crownwind M2 hero masters, portraits and review plates."""
import argparse
import io
from collections import deque

from PIL import Image, ImageDraw

from draw_prince import ROOT
from draw_windwood import Canvas

INK = "30232d"
HAIR = ("533138", "75443c", "9e6048", "c0815b", "dea074")
SKIN = ("995e52", "c68068", "e7a480", "f8c6a0", "ffdab5")
CAPE = ("43283d", "613348", "89475d", "ae6371")
CLOTH = ("415164", "637d8e", "8eabb8", "c4d2ce", "f6e1bf")
GOLD = ("976442", "d9a05f", "f4d197")
JADE = "51858b"
PIVOT = (32, 88)


def raster(canvas):
    return Image.frombytes("RGBA", (canvas.width, canvas.height),
                           b"".join(px for row in canvas.rows for px in row))


def princess_cutout(reference, bounds, size, colors):
    """Remove the concept board's connected paper, then reduce to pixel scale."""
    crop = reference.crop(bounds).convert("RGBA")
    pixels = crop.load()
    w, h = crop.size
    queue = deque((x, y) for x in range(w) for y in (0, h-1))
    queue.extend((x, y) for y in range(h) for x in (0, w-1))
    seen = set()
    while queue:
        x, y = queue.popleft()
        if not (0 <= x < w and 0 <= y < h) or (x, y) in seen:
            continue
        seen.add((x, y))
        r,g,b,_ = pixels[x,y]
        if r >= 219 and g >= 203 and b >= 178 and r-b <= 56:
            pixels[x,y] = (0,0,0,0)
            queue.extend(((x-1,y),(x+1,y),(x,y-1),(x,y+1)))
    small = crop.resize(size, Image.Resampling.LANCZOS)
    alpha = small.getchannel("A").point(lambda a: 255 if a >= 128 else 0)
    rgb = small.convert("RGB").quantize(colors=colors, dither=Image.Dither.NONE).convert("RGBA")
    rgb.putalpha(alpha)
    return rgb.crop(rgb.getbbox())


def prince_face(p, b):
    """Profile, locks and face planes in a shared 64-pixel design space."""
    p([(21,14),(21,10),(25,6),(31,4),(42,4),(47,7),(51,11),
       (52,17),(49,21),(52,26),(49,29),(48,34),(43,38),(36,37),
       (33,35),(30,36),(26,33),(24,30),(20,31),(21,25),(19,22)], INK)
    p([(23,13),(25,8),(32,5),(41,5),(46,7),(49,10),(50,15),
       (47,22),(47,29),(40,35),(34,34),(29,34),(26,29),(22,29),(23,24),(21,21)], HAIR[1])
    p([(35,14),(42,10),(46,11),(48,16),(48,21),(50,26),
       (47,28),(47,32),(43,36),(37,35),(33,32),(32,29),(29,27),
       (30,22),(34,23)], SKIN[2])
    p([(38,15),(44,12),(47,15),(47,21),(49,26),(46,27),
       (46,31),(43,34),(38,33),(36,30),(35,24)], SKIN[3])
    p([(33,23),(36,25),(35,29),(38,32),(44,34),(46,32),
       (43,36),(37,35),(33,32),(31,27)], SKIN[1])
    p([(45,20),(47,20),(47,22),(48,24),(47,25),(45,24)], SKIN[4])
    p([(40,18),(44,17),(47,18),(47,20),(43,19),(40,20)], HAIR[0])
    b(41,21,6,1,INK)
    b(42,22,4,2,CLOTH[4])
    b(44,22,2,2,JADE)
    b(45,22,1,1,INK)
    b(43,25,3,1,SKIN[1])
    b(44,30,3,1,HAIR[1])
    b(43,31,3,1,SKIN[2])
    p([(29,22),(33,22),(35,25),(33,29),(30,28),(28,25)], SKIN[1])
    b(30,23,2,2,SKIN[3])
    b(31,25,2,2,SKIN[0])
    # Swept chestnut quiff, soft crown sheen and irregular nape locks.
    p([(22,13),(25,9),(31,6),(42,6),(47,9),(49,13),(45,12),
       (40,12),(37,14),(34,19),(32,22),(29,21),(27,25),
       (26,28),(24,27),(25,21),(22,23),(23,18),(21,19)], HAIR[1])
    p([(24,13),(28,9),(34,7),(42,7),(46,9),(43,9),(37,10),
       (33,13),(31,16),(27,18),(25,21),(26,16),(23,17)], HAIR[2])
    p([(26,12),(32,8),(40,7),(44,8),(39,9),(34,10),
       (30,12),(27,14)], HAIR[3])
    b(33,8,4,1,HAIR[4])
    p([(24,22),(25,19),(26,21),(24,25),(23,27),(23,24)], HAIR[2])
    p([(39,12),(43,11),(48,12),(49,15),(47,15),(45,13)], HAIR[0])


def prince_master():
    art = Canvas(64,96)
    p,b = art.poly, art.box
    # Long cape and raised collar.
    p([(32,32),(39,34),(38,49),(28,64),(24,73),(26,77),
       (19,75),(11,82),(11,77),(3,80),(6,73),(3,74),(7,63),
       (12,51),(17,38),(25,33)],INK)
    p([(31,34),(37,36),(35,49),(26,65),(22,72),(23,74),
       (18,73),(12,79),(13,74),(6,77),(9,70),(6,71),(13,54),(19,39),(25,35)],CAPE[1])
    p([(26,36),(28,39),(21,50),(18,60),(11,72),(9,73),(16,55),(18,46),(20,40)],CAPE[2])
    p([(21,42),(24,39),(22,46),(18,54),(14,60),(17,52)],CAPE[3])
    p([(33,39),(35,44),(29,55),(24,65),(15,74),(19,65),(24,58),(26,49)],CAPE[0])
    # Trousers and leather boots.
    p([(27,58),(44,58),(47,64),(45,72),(46,82),(52,84),(52,88),
       (38,88),(37,83),(38,73),(37,67),(33,72),(31,80),(34,84),
       (33,88),(19,88),(19,83),(22,77),(23,69)],INK)
    p([(28,59),(42,59),(45,64),(43,72),(38,72),(36,65),(32,71),(24,73),(25,66)],CLOTH[0])
    p([(30,61),(35,62),(32,68),(27,70),(26,68)],CLOTH[1])
    p([(39,61),(44,63),(44,68),(41,70),(39,68)],CLOTH[1])
    for x,y,w,h in [(22,75,9,5),(21,82,11,4),(39,74,5,9),(39,84,11,2)]:
        b(x,y,w,h,HAIR[1])
    b(23,75,7,2,HAIR[3])
    b(39,74,5,2,HAIR[3])
    b(44,84,5,1,HAIR[2])
    # Linen tunic and broad split tails, lit along the right shoulder.
    p([(29,33),(36,31),(44,33),(49,38),(49,45),(46,53),
       (47,60),(49,65),(45,67),(36,65),(34,62),(32,65),
       (23,64),(21,61),(25,53),(23,45),(23,39)],INK)
    p([(30,35),(36,33),(43,34),(47,38),(47,44),(44,53),
       (45,60),(47,64),(44,65),(37,63),(35,60),(32,63),(24,62),(25,56),(27,51),(25,43)],CLOTH[2])
    p([(37,35),(42,35),(46,38),(44,48),(42,54),(43,61),
       (39,61),(36,56),(34,56),(31,61),(28,61),(31,51),(31,42)],CLOTH[3])
    p([(36,35),(41,35),(43,37),(39,39),(38,47),(36,51),(34,48),(35,43)],CLOTH[4])
    b(40,55,1,7,CLOTH[4])
    b(27,61,5,1,GOLD[1])
    b(41,63,4,1,GOLD[1])
    p([(24,50),(44,50),(46,53),(44,56),(26,55),(23,54)],HAIR[0])
    b(34,51,6,4,GOLD[0])
    b(35,51,4,2,GOLD[2])
    b(36,52,2,2,HAIR[1])
    # One leather glove on the hip, the other hand relaxed and visible.
    p([(25,36),(29,38),(30,43),(26,48),(31,52),(31,56),
       (27,58),(22,56),(18,50),(18,43),(20,39)],INK)
    p([(24,38),(28,40),(28,43),(23,48),(26,51),(23,54),
       (20,50),(20,44),(22,40)],CLOTH[3])
    p([(22,42),(25,40),(25,43),(22,47),(21,46)],CLOTH[4])
    p([(25,50),(29,52),(29,55),(27,56),(24,54)],HAIR[2])
    b(26,52,3,1,SKIN[2])
    p([(47,42),(49,42),(51,49),(50,56),(52,62),(50,65),
       (47,64),(46,60),(47,55),(46,49)],INK)
    p([(48,44),(49,46),(49,54),(48,57),(47,49)],CLOTH[1])
    b(48,58,2,4,HAIR[2])
    b(48,62,2,1,SKIN[2])
    # Neck and fastening under the profile.
    p([(32,29),(40,32),(42,35),(39,39),(34,37),(31,34)],SKIN[1])
    p([(36,33),(40,34),(40,36),(37,37),(34,34)],SKIN[3])
    b(27,38,3,3,GOLD[0])
    b(28,38,2,2,GOLD[2])
    prince_face(p,b)
    return raster(art)


def prince_portrait():
    """Redraw the same face at portrait scale and add collar and cape planes."""
    art = Canvas(192,192)
    def p(points, color):
        art.poly([(3*x-20,3*y+3) for x,y in points],color)

    def b(x,y,w,h,color):
        art.box(3*x-20,3*y+3,3*w,3*h,color)

    p([(33,27),(42,30),(44,39),(54,42),(63,49),(68,59),
       (68,64),(9,64),(10,57),(14,48),(23,43),(30,39)],INK)
    p([(30,41),(35,44),(28,54),(25,63),(10,63),(12,56),(16,49),(23,45)],CAPE[1])
    p([(22,46),(29,43),(26,51),(21,56),(19,63),(13,63),(16,55)],CAPE[2])
    p([(17,54),(21,50),(19,55),(15,61),(16,57)],CAPE[3])
    p([(43,40),(50,43),(60,47),(65,53),(67,63),(28,63),
       (30,55),(32,45)],CLOTH[2])
    p([(46,44),(52,45),(59,48),(63,54),(65,63),(44,63),(41,54)],CLOTH[3])
    p([(56,48),(61,51),(64,57),(64,61),(58,58),(54,52)],CLOTH[4])
    p([(34,32),(42,34),(43,39),(47,43),(43,48),(38,49),(33,44)],SKIN[1])
    p([(38,35),(42,35),(43,40),(45,43),(42,46),(38,46),(37,42)],SKIN[3])
    p([(32,40),(38,46),(42,47),(46,42),(51,44),(48,48),(42,52),
       (40,57),(37,56),(37,51),(30,45)],CLOTH[4])
    p([(32,43),(38,49),(39,57),(40,62),(36,63),(34,53),(29,48)],CLOTH[0])
    p([(29,43),(32,45),(30,48),(27,47),(26,45)],GOLD[0])
    b(28,44,2,2,GOLD[2])
    b(38,53,1,1,GOLD[1])
    b(38,57,1,1,GOLD[1])
    prince_face(p,b)
    # Smaller clusters make the portrait's hair, piping and skin read at 1×.
    art.poly([(46,53),(48,43),(58,36),(65,34),(59,40),(54,44),(50,53)],HAIR[3])
    art.poly([(59,44),(70,36),(85,33),(92,30),(85,29),(74,31),(65,37)],HAIR[2])
    art.poly([(52,67),(54,58),(62,52),(60,57),(57,60),(55,67)],HAIR[2])
    art.poly([(48,77),(50,70),(55,66),(53,73),(51,78)],HAIR[3])
    art.poly([(72,50),(77,44),(83,40),(91,39),(85,43),(81,48),(77,54)],HAIR[3])
    art.poly([(110,80),(116,79),(120,82),(117,85),(111,84)],"edac8b")
    art.poly([(104,87),(110,89),(114,96),(109,96),(104,92)],SKIN[2])
    art.poly([(105,111),(109,113),(106,126),(103,130),(101,126)],SKIN[2])
    art.poly([(144,150),(154,155),(163,169),(161,176),(157,165)],CLOTH[3])
    art.poly([(126,152),(132,157),(138,183),(136,190),(132,172)],CLOTH[1])
    art.poly([(110,153),(112,159),(109,176),(110,189),(107,189),(105,178)],GOLD[0])
    art.poly([(111,156),(113,158),(111,172),(110,171),(111,162)],GOLD[2])
    art.poly([(56,149),(61,147),(57,159),(50,166),(51,160)],CAPE[3])
    art.poly([(43,161),(50,156),(46,168),(36,183),(35,187),(34,184)],CAPE[2])
    # Single-pixel highlights break the scaled geometry where the light falls.
    for x,y,w,c in [(79,29,11,HAIR[4]),(72,33,7,HAIR[4]),(103,70,2,CLOTH[4]),
                     (111,69,1,CLOTH[4]),(117,81,3,SKIN[4]),(92,135,4,GOLD[2]),
                     (143,156,9,CLOTH[4]),(41,157,7,CAPE[3])]:
        art.box(x,y,w,1,c)
    return raster(art)


def anchored(sprite, center_x):
    out = Image.new("RGBA",(64,96))
    out.paste(sprite,(PIVOT[0]-center_x,PIVOT[1]-sprite.height))
    return out


def place(target, image, xy, scale=1):
    if scale != 1:
        image = image.resize((image.width*scale,image.height*scale),Image.Resampling.NEAREST)
    target.paste(image, xy, image.getchannel("A"))


def comparison(reference, princess, prince, princess_bust, prince_bust):
    sheet = Image.new("RGB",(816,530),"#e7d9c8")
    sheet.paste(reference.resize((768,169),Image.Resampling.LANCZOS),(24,30))
    draw = ImageDraw.Draw(sheet)
    draw.text((24,13),"APPROVED PRINCESS CONCEPT",fill="#30232d")
    for x, name, sprite, bust in [(24,"PRINCESS",princess,princess_bust),
                                   (420,"PRINCE",prince,prince_bust)]:
        draw.rectangle((x,230,x+372,502),fill="#efe5d7")
        draw.text((x,212),name,fill="#30232d")
        draw.line((x+10,434,x+148,434),fill="#b4a393")
        place(sheet,sprite,(x+15,258),2)
        place(sheet,bust,(x+165,251))
        draw.text((x+18,476),"64 x 96  /  2X",fill="#30232d")
        draw.text((x+169,476),"192 x 192  /  1X",fill="#30232d")
    return sheet


def windwood(princess, prince):
    assets = ROOT / "assets/environment/windwood"
    scene = Image.open(assets/"sky.png").convert("RGB")
    place(scene,Image.open(assets/"forest.png").convert("RGBA"),(0,0))
    atlas = Image.open(assets/"tiles.png").convert("RGBA")
    tiles = [atlas.crop((i*16,0,(i+1)*16,16)) for i in range(11)]
    for x in range(30):
        for row in range(13,17):
            variant = (x*17 + row*7 + x//3) % 2
            place(scene,tiles[0 if row == 13 else 1+variant],(x*16,row*16))
    for index,x in [(7,2),(9,5),(7,8),(9,18),(7,21),(9,27)]:
        place(scene,tiles[index],(16*x,192))
    for x in range(23,28):
        place(scene,tiles[4],(x*16,160))
        place(scene,tiles[3],(x*16,176))
    place(scene,tiles[7],(25*16,144))
    place(scene,princess,(159-PIVOT[0],208-PIVOT[1]))
    place(scene,prince,(235-PIVOT[0],208-PIVOT[1]))
    return scene


def render(reference):
    princess = anchored(princess_cutout(reference,(143,18,330,316),(53,84),44),29)
    princess_source = princess_cutout(reference,(714,6,1134,325),(184,140),56)
    princess_bust = Image.new("RGBA",(192,192))
    princess_bust.paste(princess_source,((192-princess_source.width)//2,35))
    prince = prince_master()
    prince_bust = prince_portrait()
    for sprite in (princess,prince):
        assert sprite.size == (64,96) and sprite.getbbox()[3] == PIVOT[1]
        assert sprite.getchannel("A").getextrema() == (0,255)
        assert 0 < sprite.getbbox()[0] < sprite.getbbox()[2] < 64
    for bust in (princess_bust,prince_bust):
        assert bust.size == (192,192) and bust.getchannel("A").getextrema() == (0,255)
    return {
        "characters/princess_v3_master.png": princess,
        "characters/princess_v3_portrait.png": princess_bust,
        "characters/prince_v2_master.png": prince,
        "characters/prince_v2_portrait.png": prince_bust,
        "previews/hero_scale_comparison.png": comparison(reference,princess,prince,princess_bust,prince_bust),
        "previews/hero_windwood_mockup.png": windwood(princess,prince),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference",help="user-approved 1536×338 princess concept")
    parser.add_argument("--check",action="store_true")
    args = parser.parse_args()
    reference = Image.open(args.reference).convert("RGB")
    if reference.size != (1536,338):
        parser.error("expected the 1536×338 approved concept")
    for relative, image in render(reference).items():
        path = ROOT/"assets"/relative
        output = io.BytesIO()
        image.save(output,format="PNG")
        if args.check:
            if not path.is_file() or path.read_bytes() != output.getvalue():
                raise SystemExit(f"Stale or missing: {path}")
        else:
            path.write_bytes(output.getvalue())


if __name__ == "__main__":
    main()

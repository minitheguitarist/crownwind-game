"""Articulate the approved Crownwind hero pixels on a 64×96 animation grid."""
import argparse
import hashlib
import io
import json
import math
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

from draw_hero_rebuild import place, princess_cutout, windwood
from draw_prince import ROOT

CELL = (64, 96)
PIVOT = (32, 88)
ASSETS = ROOT / "assets"
# Prince frames use the approved study's front-facing gameplay artwork.
PRINCE_CORE = ((22,4),(42,4),(46,13),(42,25),(47,32),(46,39),
               (45,42),(45,59),(47,64),(24,64),(20,57),(20,46),
               (17,41),(17,31),(23,25),(23,22),(18,17),(18,10))
CAPE_MASK = ((0,26),(32,23),(32,34),(25,40),(23,59),(20,72),
             (20,85),(0,85))
LEFT_ARM = ((19,37),(24,35),(28,38),(28,46),(29,51),(31,56),
            (27,61),(22,61),(19,58),(16,49),(15,43))
RIGHT_ARM = ((43,36),(47,36),(52,40),(52,48),(55,56),(51,62),
             (46,61),(43,56),(43,48))
PRINCESS_LEFT = ((24,82),(34,82),(35,87),(24,87))
PRINCESS_RIGHT = ((42,82),(50,82),(53,85),(52,87),(42,87))


def empty():
    return Image.new("RGBA", CELL)


def mask(source, points):
    alpha = Image.new("L", CELL)
    ImageDraw.Draw(alpha).polygon(points, fill=255)
    layer = source.copy()
    layer.putalpha(ImageChops.multiply(alpha, source.getchannel("A")))
    return layer


def shift(layer, x=0, y=0):
    out = empty()
    out.paste(layer, (x, y))
    return out


def band_warp(layer, start, end, amount, wave=0, rise=0):
    """Nearest-neighbor cloth displacement, fixed at the attachment row."""
    out = empty()
    for y in range(CELL[1]):
        t = max(0, min(1, (y-start)/(end-start)))
        dx = round(amount*t + wave*math.sin(math.pi*t))
        destination_y = y - round(rise*t*t)
        row = layer.crop((0,y,CELL[0],y+1))
        out.alpha_composite(row, (dx,destination_y))
    return out


def segment(layer, a, b, c, d):
    """Map the source bone a→b onto c→d. Width stays constant."""
    sx, sy = b[0]-a[0], b[1]-a[1]
    tx, ty = d[0]-c[0], d[1]-c[1]
    source_length, target_length = math.hypot(sx,sy), math.hypot(tx,ty)
    su, sv = sx/source_length, sy/source_length
    tu, tv = tx/target_length, ty/target_length
    ratio = source_length/target_length
    xx, xy = su*tu*ratio + sv*tv, su*tv*ratio - sv*tu
    yx, yy = sv*tu*ratio - su*tv, sv*tv*ratio + su*tu
    return layer.transform(CELL, Image.Transform.AFFINE,
                           (xx,xy,a[0]-xx*c[0]-xy*c[1],
                            yx,yy,a[1]-yx*c[0]-yy*c[1]),
                           Image.Resampling.NEAREST)


def stack(*layers):
    out = empty()
    for layer in layers:
        out.alpha_composite(layer)
    return out


def prince_source(sheet):
    crop = princess_cutout(sheet, (43,139,233,431),(53,83),64)
    out = empty()
    out.paste(crop, (4,88-crop.height))
    # Remove pale board trapped in the gaps at the hem and between the soles.
    pixels = out.load()
    for y in range(63,88):
        for x in range(CELL[0]):
            r,g,b,a = pixels[x,y]
            if a and r > 216 and g > 208 and b > 178 and r-b < 58:
                pixels[x,y] = (0,0,0,0)
    return out


def princess_source():
    source = Image.open(ASSETS/"characters/princess_v3_master.png").convert("RGBA")
    pixels = source.load()
    # Clear the concept's ground stripe and the paper between the two boots.
    for y in range(84,88):
        for x in range(CELL[0]):
            if 24 <= x <= 34 or 42 <= x <= 52:
                continue
            r,g,b,_ = pixels[x,y]
            if y == 87 or (r > 145 and g > 110 and b > 75 and r-b < 100):
                pixels[x,y] = (0,0,0,0)
    return source


def boot_parts(source, near):
    if near:
        upper = ((24,60),(36,60),(35,67),(34,73),(24,73),(22,69))
        lower = ((23,69),(34,69),(34,76),(33,83),(35,88),(22,88),(21,84))
        return mask(source,upper),mask(source,lower),(29,61),(29,73),(28,86)
    upper = ((36,60),(46,60),(46,70),(44,74),(36,74),(35,67))
    lower = ((36,71),(45,71),(46,80),(55,85),(55,88),(36,88),(36,82))
    return mask(source,upper),mask(source,lower),(40,61),(41,73),(42,86)


def leg(parts, hip, knee, foot, ground):
    upper,lower,a,b,c = parts
    out = stack(segment(upper,a,b,hip,knee),segment(lower,b,c,knee,foot))
    if out.getbbox():
        # Rasterization can shift a sole by one pixel. Normalize planted contacts.
        sole = PIVOT[1] if ground else min(PIVOT[1]-1,foot[1]+2)
        out = shift(out,y=sole-out.getbbox()[3])
    return out


# torso y, cape tip x, cape fold, near knee/sole, far knee/sole, arm swing, ground
RUN = [
    (0,-2, 0,(37,72),(46,86),(30,72),(20,82),-5,0),
    (1,-3,-1,(34,73),(36,86),(31,71),(18,77),-3,0),
    (0,-2, 1,(31,74),(28,86),(40,69),(35,79), 1,0),
    (-1,-1,2,(28,73),(21,84),(43,71),(48,81), 4,None),
    (0,-2, 0,(30,72),(20,81),(43,73),(47,86), 5,1),
    (1,-3,-1,(29,71),(20,77),(39,73),(38,86), 3,1),
    (0,-2, 1,(39,69),(34,79),(36,74),(30,86),-1,1),
    (-1,-1,2,(43,71),(48,81),(29,73),(22,84),-4,None),
]
JUMP = [
    (2,-1,1,(32,76),(26,86),(43,75),(45,86),-1,0),
    (-2,0,1,(36,67),(29,80),(43,68),(43,81),3,None),
    (-4,2,1,(40,64),(34,75),(43,68),(45,80),5,None),
    (-3,1,2,(37,66),(33,79),(43,69),(44,82),4,None),
]
FALL = [
    (-3,-2,2,(33,68),(29,80),(43,69),(45,82),2,None),
    (-2,-3,2,(32,70),(29,83),(43,71),(44,84),1,None),
    (-2,-1,3,(33,71),(28,84),(43,70),(45,84),0,None),
    (-3,-2,1,(32,69),(28,81),(43,70),(45,83),1,None),
]


def prince_action(source, pose):
    y, cape_x, fold, nk, nf, fk, ff, swing, ground = pose
    cape = band_warp(mask(source,CAPE_MASK),32,82,cape_x,fold,3+fold)
    torso = mask(source,PRINCE_CORE)
    if fold:
        # Bend only the trailing points of the back locks. Face pixels stay fixed.
        for row in range(15,21):
            lock = torso.crop((17,row,28,row+1))
            torso.paste((0,0,0,0),(17,row,27,row+1))
            torso.paste(lock,(16,row))
    near = leg(boot_parts(source,True),(29,60+y),nk,nf,ground==0)
    far = leg(boot_parts(source,False),(40,59+y),fk,ff,ground==1)
    near_arm = segment(mask(source,LEFT_ARM),(22,38),(25,57),
                       (22,38+y),(25+swing,57+y-abs(swing)//3))
    far_arm = segment(mask(source,RIGHT_ARM),(45,38),(49,58),
                      (45,38+y),(49-swing//2,58+y-abs(swing)//3))
    return stack(shift(cape,y=y),far,near,far_arm,shift(torso,y=y),near_arm)


def prince_idle(source, sway, fold):
    # Only the trailing fabric moves. Leave the canonical face, armor and soles intact.
    edge = mask(source,((0,43),(17,43),(17,55),(19,66),(19,86),(0,86)))
    body = source.copy()
    body.putalpha(ImageChops.subtract(source.getchannel("A"),edge.getchannel("A")))
    return stack(band_warp(edge,43,82,sway,fold),body)


def princess_frame(source, hair, hem, step, lift=0, react=0):
    hair_cut = ((0,22),(31,22),(35,25),(34,32),(30,36),(29,44),
                (28,51),(31,55),(27,58),(0,58))
    skirt_cut = ((0,55),(27,55),(34,55),(46,47),(55,46),(62,82),(0,82))
    lock = mask(source,hair_cut)
    skirt = mask(source,skirt_cut)
    boots = [mask(source,points) for points in (PRINCESS_LEFT,PRINCESS_RIGHT)]
    low_alpha = ImageChops.lighter(skirt.getchannel("A"),
                                  ImageChops.lighter(*(boot.getchannel("A") for boot in boots)))
    removed = ImageChops.lighter(low_alpha,lock.getchannel("A"))
    upper = source.copy()
    upper.putalpha(ImageChops.subtract(source.getchannel("A"),removed))
    feet = stack(shift(boots[0],-step,-int(step<0)), shift(boots[1],step,-int(step>0)))
    rear = band_warp(lock,25,53,hair,-hair/3)
    dress = band_warp(skirt,51,81,hem,-hem/2)
    # One-pixel shoulder recoil is separate from the dress and rear hair.
    body = shift(upper,y=lift)
    if react:
        sleeve_cut = ((33,34),(39,34),(41,39),(39,47),(39,52),(36,56),
                      (30,55),(28,52),(32,47),(33,42))
        sleeve = mask(source,sleeve_cut)
        reach = segment(sleeve,(36,38),(33,54),(36,38+lift),(39+react,48+lift))
        body = stack(body,reach)
    return stack(feet,dress,rear,body)


def clips(prince, princess):
    return {
        "prince_v3": {
            "idle": (5,True,[prince, *(prince_idle(prince,*pose) for pose in
                                      [(-1,1),(-2,1),(-1,0)])]),
            "run": (12,True,[prince_action(prince,pose) for pose in RUN]),
            "jump": (10,False,[prince_action(prince,pose) for pose in JUMP]),
            "fall": (8,True,[prince_action(prince,pose) for pose in FALL]),
        },
        "princess_v4": {
            "idle": (5,True,[princess, *(princess_frame(princess,*p) for p in
                                        [(0,1,0),(-1,0,0),(-1,1,0)])]),
            "wind_idle": (7,True,[princess_frame(princess,*p) for p in
                                  [(-2,0,0),(-3,-1,0),(-4,0,0),(-5,-2,0),
                                   (-4,-3,0),(-2,-1,0)]]),
            "walk": (9,True,[princess_frame(princess,*p) for p in
                             [(-1,1,3),(-2,1,1),(-2,-1,1),(0,-1,-2),
                              (-1,-1,-3),(-2,0,-1)]]),
            "reaction": (7,False,[princess_frame(princess,*p) for p in
                                   [(0,-1,0),(-3,1,0,-1,2),(-2,1,0,-1,1),
                                    (-1,1,0,0,1)]]),
        },
    }


def atlas_for(name, tracks):
    frames = [frame for _,_,sequence in tracks.values() for frame in sequence]
    assert len({stack(frame).tobytes() for frame in frames}) == len(frames)
    atlas = Image.new("RGBA",(CELL[0]*len(frames), CELL[1]))
    manifest = dict(schema_version=1,character_id=name,frame_width=CELL[0],
                    frame_height=CELL[1],pivot=dict(zip(("x","y"),PIVOT)),animations={})
    index = 0
    for clip,(fps,loop,sequence) in tracks.items():
        manifest["animations"][clip] = dict(frames=list(range(index,index+len(sequence))),
                                            fps=fps,loop=loop)
        for i,frame in enumerate(sequence):
            left,top,right,bottom = frame.getbbox()
            assert 0 < left < right < CELL[0] and 0 < top < bottom <= PIVOT[1], (name,clip,i,frame.getbbox())
            assert frame.getchannel("A").getextrema() == (0,255)
            if name == "princess_v4" or clip == "idle" or (clip,i) == ("jump",0):
                assert bottom == PIVOT[1]
            if clip == "run":
                assert (bottom == PIVOT[1]) == (RUN[i][-1] is not None)
            atlas.paste(frame,(index*CELL[0],0))
            index += 1
    return atlas, manifest


def contact_sheet(heroes):
    image = Image.new("RGB",(737,929),"#e4d6c3")
    draw = ImageDraw.Draw(image)
    draw.text((15,11),"CROWNWIND  /  HERO ANIMATION FRAMES AT 1X",fill="#30232d")
    row = 0
    for hero,tracks in heroes.items():
        for clip,(fps,_,frames) in tracks.items():
            y = 34 + row*110
            draw.text((15,y+10),hero.replace("_"," ").upper(),fill="#30232d")
            draw.text((15,y+29),f"{clip.replace('_',' ')}  /  {fps} fps",fill="#30232d")
            for x,frame in enumerate(frames):
                left = 143+x*72
                draw.rectangle((left,y,left+63,y+95),fill="#f2e7d8")
                draw.line((left,y+88,left+63,y+88),fill="#ad9a85")
                place(image,frame,(left,y))
            row += 1
    return image


def write(path, content, check):
    if isinstance(content,Image.Image):
        output = io.BytesIO()
        content.save(output,format="PNG")
        content = output.getvalue()
    if check:
        if not path.is_file() or path.read_bytes() != content:
            raise SystemExit(f"Stale or missing: {path}")
    else:
        path.write_bytes(content)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check",action="store_true")
    parser.add_argument("--approved-sheet",help="optional original 1448×1086 prince reference")
    args = parser.parse_args()
    source_path = ASSETS/"characters/prince_v3_animation_source.png"
    if args.approved_sheet:
        with Image.open(args.approved_sheet) as sheet:
            if sheet.size != (1448,1086):
                parser.error("expected the approved 1448×1086 sheet")
            prince = prince_source(sheet.convert("RGB"))
        write(source_path,prince,args.check)
        print("Approved sheet SHA-256",hashlib.sha256(Path(args.approved_sheet).read_bytes()).hexdigest())
    else:
        prince = Image.open(source_path).convert("RGBA")
    princess = princess_source()
    heroes = clips(prince,princess)
    for name,tracks in heroes.items():
        atlas,manifest = atlas_for(name,tracks)
        write(ASSETS/f"characters/{name}_atlas.png",atlas,args.check)
        write(ROOT/f"content/characters/{name}.json",
              (json.dumps(manifest,indent=2)+"\n").encode(),args.check)
    write(ASSETS/"previews/hero_animation_preview.png",contact_sheet(heroes),args.check)
    scene = windwood(heroes["princess_v4"]["wind_idle"][2][3],heroes["prince_v3"]["run"][2][0])
    write(ASSETS/"previews/hero_windwood_preview.png",scene,args.check)


if __name__ == "__main__":
    main()

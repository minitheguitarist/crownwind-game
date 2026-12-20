"""Draw four right-facing Prince V3 motion studies from the approved source."""
import argparse
import math
from dataclasses import dataclass

from PIL import Image, ImageDraw

from draw_hero_animations import ASSETS, CELL, PIVOT, mask, segment, shift, stack
from draw_hero_rebuild import place, raster
from draw_windwood import Canvas

INK = "32212c"
NAVY = ("292940", "3a4261", "545d7d")
LEATHER = ("51303a", "75463e", "a66b50")
STEEL = ("534654", "796a75", "ab9aa0")
GOLD = ("975c40", "ca8f55", "efbf78")
CLOTH = ("481f35", "692c42", "893a51", "aa5264")


@dataclass(frozen=True)
class Pose:
    name: str
    pelvis: tuple
    shoulder: tuple
    near_leg: tuple
    far_leg: tuple
    near_arm: tuple
    far_arm: tuple
    cape_edge: tuple
    cape_ridge: tuple
    grounded: bool = False


# Angles go clockwise from down, positive values point screen-right.
POSES = (
    Pose("run_contact",(30,61),(38,33),(42,25),(-49,-31),
         (-42,-66),(28,155),
         ((22,32),(12,37),(3,40),(5,48),(2,53),(13,54),(24,49),(34,42)),
         ((23,34),(13,42),(5,45),(12,47),(23,43),(30,38)),True),
    Pose("jump_takeoff",(30,60),(33,33),(65,-8),(-39,4),
         (103,159),(130,143),
         ((23,33),(14,40),(12,56),(6,70),(7,83),(14,87),(21,77),(24,61),(31,52)),
         ((24,36),(18,45),(17,59),(9,79),(13,83),(19,73),(22,57)),True),
    Pose("jump_apex",(31,58),(33,30),(92,-48),(130,-33),
         (65,141),(-24,-98),
         ((27,29),(16,33),(9,42),(4,54),(3,64),(8,72),(17,71),(24,63),(30,48)),
         ((25,34),(17,41),(13,49),(7,63),(10,68),(16,58),(21,50))),
    Pose("fall",(32,55),(32,27),(27,12),(-36,-2),
         (-127,-167),(103,122),
         ((28,30),(19,23),(14,16),(7,13),(4,18),(7,26),(3,30),(9,35),(21,39),(29,42)),
         ((7,17),(11,21),(17,26),(26,34),(23,36),(14,31),(9,25))),
)


def endpoint(origin, angle, length):
    radians = math.radians(angle)
    return (origin[0] + math.sin(radians)*length,
            origin[1] + math.cos(radians)*length)


def surface(start, end, radius, near_radius=None):
    dx,dy = end[0]-start[0],end[1]-start[1]
    length = math.hypot(dx,dy)
    nx,ny = -dy/length,dx/length
    near_radius = radius if near_radius is None else near_radius
    return tuple((round(x),round(y)) for x,y in (
        (start[0]+nx*radius,start[1]+ny*radius),
        (end[0]+nx*near_radius,end[1]+ny*near_radius),
        (end[0]-nx*near_radius,end[1]-ny*near_radius),
        (start[0]-nx*radius,start[1]-ny*radius)))


def blend(a, b, t):
    return (a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t)


def bar(canvas, a, b, radius, fill, tip=None):
    canvas.poly(surface(a,b,radius,tip),fill)


def leg(art, hip, angles, near, planted=False):
    # Both legs share the same joint lengths. Keep the loaded sole horizontal.
    knee = endpoint(hip,angles[0],13)
    ankle = endpoint(knee,angles[1],14)
    if planted:
        # Solve the shin against the ground instead of stretching it to reach.
        horizontal = math.sqrt(max(0, 14**2 - (83-knee[1])**2))
        ankle = (knee[0] + math.copysign(horizontal, angles[1]), 83)
    toe = (min(59,ankle[0]+7),ankle[1]+1)
    heel = (ankle[0]-3,ankle[1]+2)
    bar(art,hip,blend(knee,ankle,.18),5,INK,4.2)
    bar(art,blend(hip,knee,.12),blend(knee,ankle,.07),3.6,NAVY[1 if near else 0],3)
    bar(art,blend(hip,knee,.21),blend(hip,knee,.83),1.5,NAVY[2 if near else 1])
    bar(art,blend(hip,knee,.86),ankle,4.0,INK,3.2)
    bar(art,blend(knee,ankle,.12),blend(knee,ankle,.95),2.7,LEATHER[1 if near else 0],2.3)
    bar(art,blend(knee,ankle,.08),blend(knee,ankle,.24),3.4,GOLD[0],3.3)
    bar(art,blend(knee,ankle,.11),blend(knee,ankle,.19),2.6,GOLD[1])
    ax,ay = map(round,ankle)
    tx,ty = map(round,toe)
    hx,hy = map(round,heel)
    if not planted:
        tx = min(60,tx)
        ty = min(85,ty)
    sole = 88 if planted else min(87,ty+3)
    art.poly([(hx,hy),(ax-2,ay-4),(ax+2,ay-4),(ax+4,ay-1),
              (tx,ty),(tx+1,sole),(hx,sole)],INK)
    art.poly([(hx+1,hy),(ax,ay-3),(ax+2,ay-3),(ax+4,ay),
              (tx-1,ty+1),(tx,sole-1),(hx+1,sole-1)],LEATHER[1 if near else 0])
    art.box(tx-4,sole-2,3,1,LEATHER[2])


def arm(art, shoulder, angles, near):
    elbow = endpoint(shoulder,angles[0],10)
    wrist = endpoint(elbow,angles[1],11)
    fist = endpoint(wrist,angles[1],5)
    bar(art,shoulder,blend(elbow,wrist,.2),5 if near else 4,INK,3.8)
    bar(art,blend(shoulder,elbow,.10),blend(elbow,wrist,.08),3.7 if near else 2.7,NAVY[2 if near else 1],2.9)
    bar(art,blend(shoulder,elbow,.65),blend(elbow,wrist,.06),3.1,"d3ad8d",2.8)
    bar(art,elbow,fist,4.0 if near else 3.5,INK,3.0)
    for a,b in ((.07,.29),(.34,.57),(.62,.84)):
        bar(art,blend(elbow,fist,a),blend(elbow,fist,b),2.7,STEEL[1 if near else 0],2.4)
        bar(art,blend(elbow,fist,a),blend(elbow,fist,a+.05),2.7,GOLD[1 if near else 0])
        dot = blend(elbow,fist,(a+b)/2)
        art.box(round(dot[0]),round(dot[1]),1,1,STEEL[2])
    bar(art,blend(elbow,fist,.85),blend(elbow,fist,.97),2.3,LEATHER[1])
    art.box(round(fist[0]),round(fist[1]),1,1,GOLD[0])


def cape(pose):
    art = Canvas(*CELL)
    art.poly(pose.cape_edge,INK)
    # Pixel borders are preserved by the slightly inset fabric field.
    points = pose.cape_edge
    center = (sum(x for x,_ in points)/len(points),sum(y for _,y in points)/len(points))
    art.poly([tuple(map(round,blend(point,center,.15))) for point in points],CLOTH[1])
    art.poly(pose.cape_ridge,CLOTH[2])
    for a,b in zip(pose.cape_ridge[1:4],pose.cape_ridge[2:5]):
        bar(art,blend(a,center,.1),blend(b,center,.1),.65,CLOTH[3])
    # Warm lining shows on the turn at the far tip, rather than outlining the whole cape.
    a,b,c = points[3:6]
    art.poly((tuple(map(round,blend(a,center,.2))),
              tuple(map(round,blend(b,center,.23))),
              tuple(map(round,blend(c,center,.23))),
              tuple(map(round,blend(b,center,.48)))),GOLD[0])
    return raster(art)


def pose_frame(source, pose):
    # Keep the head pixel-for-pixel. Lean the chest as one continuous piece about the hip.
    face = mask(source,((20,3),(45,3),(47,14),(46,23),(40,26),
                        (33,26),(29,28),(27,25),(23,22),(19,17),(19,10)))
    chest = mask(source,((28,24),(41,24),(45,29),(46,34),(44,41),
                         (45,51),(46,61),(42,62),(25,62),(26,55),
                         (25,48),(24,40),(17,39),(17,33),(21,28)))
    px,py = pose.pelvis
    sx,sy = pose.shoulder
    torso = segment(chest,(35,58),(34,31),(px,py),(sx,sy))
    face = shift(face,sx-34,sy-31)
    far = Canvas(*CELL)
    near = Canvas(*CELL)
    leg(far,(px+5,py),pose.far_leg,False,pose.name=="jump_takeoff")
    leg(near,(px-2,py),pose.near_leg,True,pose.name=="run_contact")
    far_arm = Canvas(*CELL)
    near_arm = Canvas(*CELL)
    arm(far_arm,(sx+6,sy+5),pose.far_arm,False)
    arm(near_arm,(sx-8,sy+5),pose.near_arm,True)
    return stack(cape(pose),raster(far),raster(near),raster(far_arm),torso,face,raster(near_arm))


def comparison(frames, rejected):
    sheet = Image.new("RGB",(610,794),"#e1d5c5")
    draw = ImageDraw.Draw(sheet)
    draw.text((18,12),"CROWNWIND  /  PRINCE V3 MOTION KEYS",fill="#301f2c")
    rows = [
        (38,"PREVIOUS JUMP / FALL",rejected,False),
        (228,"PREVIOUS SILHOUETTES  /  1X",rejected,True),
        (418,"NEW KEYS  /  1X",frames,False),
        (608,"NEW SILHOUETTES  /  1X",frames,True),
    ]
    labels = ["JUMP 12","JUMP 14","FALL 16","FALL 18"]
    for y,title,images,silhouette in rows:
        draw.text((18,y),title,fill="#301f2c")
        for i,frame in enumerate(images):
            x = 18+i*148
            draw.rectangle((x,y+16,x+126,y+151),fill="#f0e7d8" if not silhouette else "#eef2e6")
            draw.line((x+9,y+125,x+117,y+125),fill="#a99889")
            if silhouette:
                art = Image.new("RGBA",CELL,"#342934")
                art.putalpha(frame.getchannel("A"))
            else:
                art = frame
            place(sheet,art,(x+31,y+37))
            label = labels[i] if y<418 else POSES[i].name.upper().replace("_"," ")
            draw.text((x+8,y+159),label,fill="#301f2c")
    return sheet


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check",action="store_true")
    args = parser.parse_args()
    source = Image.open(ASSETS/"characters/prince_v3_animation_source.png").convert("RGBA")
    atlas = Image.open(ASSETS/"characters/prince_v3_atlas.png").convert("RGBA")
    rejected = [atlas.crop((64*i,0,64*(i+1),96)) for i in (12,14,16,18)]
    frames = [pose_frame(source,pose) for pose in POSES]
    assert len({frame.getchannel("A").tobytes() for frame in frames}) == 4
    for pose,frame in zip(POSES,frames):
        assert frame.size == CELL and frame.getchannel("A").getextrema() == (0,255)
        x,y,w,h = frame.getbbox()
        assert 0 < x < w < 64 and 0 < y < h <= PIVOT[1], (pose.name,frame.getbbox())
        assert (h == PIVOT[1]) == pose.grounded, (pose.name,h)
    outputs = {f"characters/prince_v3_key_{pose.name}.png": frame for pose,frame in zip(POSES,frames)}
    outputs["previews/prince_v3_keypose_comparison.png"] = comparison(frames,rejected)
    if args.check:
        for path,expected in outputs.items():
            with Image.open(ASSETS/path) as actual:
                assert actual.mode == expected.mode and actual.size == expected.size
                assert actual.tobytes() == expected.tobytes(), path
    else:
        for path,image in outputs.items():
            image.save(ASSETS/path)


if __name__ == "__main__":
    main()

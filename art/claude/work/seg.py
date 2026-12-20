from PIL import Image
import numpy as np, colorsys
def classify(a):
    H,W=a.shape[:2]; cls=np.zeros((H,W),int)  # 0 empty
    for y in range(H):
        for x in range(W):
            r,g,b,al=a[y,x]
            if al==0: continue
            h,s,v=colorsys.rgb_to_hsv(r/255,g/255,b/255); h*=360
            if v<0.2: cls[y,x]=1 # outline
            elif 200<=h<=265 and s>0.2: cls[y,x]=2 # blue
            elif s<0.2: cls[y,x]=3 # steel/grey
            elif (h>=320 or h<=6) and s>0.38: cls[y,x]=4 # burgundy
            elif v>0.8 and 24<=h<=40: cls[y,x]=5 # light tan / gold / skin
            else: cls[y,x]=6 # brown/orange
    return cls
COL=[(0,0,0,0),(20,20,20,255),(60,90,230,255),(200,200,200,255),(220,30,60,255),(250,220,120,255),(150,90,40,255)]

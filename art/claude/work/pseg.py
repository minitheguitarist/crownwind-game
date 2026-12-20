import numpy as np, colorsys
def pclass(a):
    H,W=a.shape[:2]; c=np.zeros((H,W),int)
    for y in range(H):
        for x in range(W):
            r,g,b,al=a[y,x]
            if al==0: continue
            h,s,v=colorsys.rgb_to_hsv(r/255,g/255,b/255); h*=360
            if v<0.22: c[y,x]=1                       # outline
            elif 80<=h<=200: c[y,x]=7                 # green ornament
            elif 26<=h<=55 and s>=0.45 and v>=0.55: c[y,x]=2   # hair
            elif (h<=22 or h>=330) and s>=0.35 and v<0.62: c[y,x]=3  # ribbon / dark red-brown
            elif s<0.33 and v>=0.7: c[y,x]=4          # dress / sleeve light
            elif v>=0.62: c[y,x]=5                    # pink/skin mid
            else: c[y,x]=6                            # misc mid-dark
    return c
CH=' .HRDsmG'

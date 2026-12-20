import unittest, numpy as np
from work.sprites import common, extract, checks

def blank(): return np.zeros((96,64,4),int)

class TestChecks(unittest.TestCase):
    def test_extract_prince_master_size(self):
        m=extract.extract_master('input/refs/design_study.webp',(40,130,252,445),80)
        self.assertEqual(m.shape,(96,64,4))
        ys=np.where(m[:,:,3].any(1))[0]
        self.assertEqual(ys.max(),87)
        self.assertLessEqual(abs((ys.max()-ys.min()+1)-80),1)
        cols={tuple(p[:3]) for p in m.reshape(-1,4) if p[3]}
        self.assertLessEqual(len(cols),32)
    def test_face_offsets_identity(self):
        f=blank(); f[10:24,36:52]=[200,150,120,255]; f[15,40]=[0,0,0,255]
        self.assertEqual(checks.face_offsets([f,f,f],(10,24,36,52)),[(0,0,0)]*3)
    def test_leg_blobs_counts_two(self):
        f=blank(); f[75:80,40:45]=255; f[75:80,50:55]=255
        self.assertEqual(checks.leg_blobs(f,(70,88,34,64)),2)
    def test_ground_ok_rejects_row_88(self):
        f=blank(); f[87,30]=255; self.assertTrue(checks.ground_ok(f)); f[88,30]=255; self.assertFalse(checks.ground_ok(f))
    def test_edges_clear_rejects_x0(self):
        f=blank(); f[40,10]=255; self.assertTrue(checks.edges_clear(f)); f[40,0]=255; self.assertFalse(checks.edges_clear(f))
    def test_interior_holes_detects_hole(self):
        f=blank(); f[40:50,20:30]=255; f[45,25]=0
        self.assertEqual(checks.interior_holes(f,(0,96,0,64)),1)
    def test_slide_ratio_perfect(self):
        frames=[]
        for k in range(4):
            f=blank(); x=40-5*k; f[82:88,x:x+6]=255; frames.append(f)
        self.assertAlmostEqual(checks.slide_ratio(frames,10,50),1.0,delta=0.05)
    def test_common_shift_and_over(self):
        a=blank(); a[10,10]=[1,2,3,255]
        b=common.shift(a,2,3); self.assertEqual(tuple(b[13,12]),(1,2,3,255))
        c=common.over(blank(),b); self.assertEqual(tuple(c[13,12]),(1,2,3,255))

if __name__=='__main__': unittest.main()

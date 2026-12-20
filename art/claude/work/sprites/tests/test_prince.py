import unittest, os, tempfile, numpy as np
from work.sprites import common, checks, prince

MASTER=common.load('work/sprites/parts/prince_master.png')
CLIPS=prince.build(MASTER)
GROUND_SPEED=260   # 130 units/s * PIXELS_PER_UNIT 2 (crownwind-integration e550877)

class TestPrince(unittest.TestCase):
    def test_clip_lengths(self):
        self.assertEqual(len(CLIPS['idle']),4)
        self.assertEqual(len(CLIPS['run']),6)
        self.assertEqual(len(CLIPS['jump']),3)
        self.assertEqual(len(CLIPS['fall']),2)
    def test_face_locked(self):
        for name,frames in CLIPS.items():
            offs=checks.face_offsets(frames,prince.FACE_BOX)
            self.assertTrue(all(r==0 for _,_,r in offs),f'{name}: {offs}')
    def test_no_extra_leg_blobs(self):
        for name,frames in CLIPS.items():
            for k,f in enumerate(frames):
                self.assertLessEqual(checks.leg_blobs(f,(70,88,34,64)),2,f'{name}[{k}]')
    def test_ground_and_edges(self):
        for name,frames in CLIPS.items():
            for k,f in enumerate(frames):
                self.assertTrue(checks.ground_ok(f),f'{name}[{k}] ground')
                self.assertTrue(checks.edges_clear(f),f'{name}[{k}] edge')
    def test_no_interior_holes(self):
        for name,frames in CLIPS.items():
            for k,f in enumerate(frames):
                self.assertEqual(checks.interior_holes(f,(26,70,20,60)),0,f'{name}[{k}]')
    def test_jump_phases_differ(self):
        j=CLIPS['jump']
        for a in range(3):
            for b in range(a+1,3):
                d=int(((j[a][60:88]!=j[b][60:88]).any(2)).sum())
                self.assertGreaterEqual(d,40,f'jump {a} vs {b}: {d}')
    def test_fall_differs_from_jump_apex(self):
        d=int(((CLIPS['fall'][0][60:88]!=CLIPS['jump'][2][60:88]).any(2)).sum())
        self.assertGreaterEqual(d,40)
    def test_far_boot_is_profile_copy(self):
        p=prince.parts(MASTER)
        near,far=p['near_boot'],p['far_boot']
        np.testing.assert_array_equal(near[:,:,3]>0, far[:,:,3]>0)
        m=(near[:,:,3]>0)&(near[:,:,:3].max(2)>70)
        self.assertTrue((far[m][:,:3].sum(1) < near[m][:,:3].sum(1)).all())
    def test_run_slide_ratio_reported(self):
        d=tempfile.mkdtemp(); path=os.path.join(d,'notes.md')
        ratio=prince.report_run(CLIPS,GROUND_SPEED,path)
        self.assertGreater(ratio,0)
        self.assertIn('kayma oranı',open(path).read())
    def test_run_foot_step_limits(self):
        self.assertLessEqual(prince.CLIP_FPS['run'],14)
        r=checks.slide_ratio(CLIPS['run'],prince.CLIP_FPS['run'],GROUND_SPEED,loop=True)
        self.assertLessEqual(r*GROUND_SPEED/prince.CLIP_FPS['run'],8.5)   # planted foot <= ~8 px/frame

if __name__=='__main__': unittest.main()

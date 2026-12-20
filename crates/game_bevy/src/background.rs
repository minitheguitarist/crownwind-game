//! Windwood backdrop plates (sky, distant forest).
//!
//! Both plates are 480×270 texels, drawn at 1 unit per texel (legacy
//! density). Since M2 the view is 320×180 units, so a plate is larger than
//! the view and is shown cropped (sky top-aligned, forest bottom-aligned).
//! The plates are **not** horizontally
//! seamless, so they are never repeated naïvely:
//! - **Sky** is locked to the view (no parallax). It is the most distant
//!   layer, so a fixed sky reads as "infinitely far away".
//! - **Forest** scrolls horizontally at [`FOREST_PARALLAX`] using copies
//!   that alternate between normal and mirrored. A mirrored neighbour shares
//!   the exact same edge column, so there is no hard seam or gap. Vertically
//!   it stays locked to the view bottom (no edge can be exposed).
//!
//! Set `FOREST_PARALLAX` to 0.0 to lock the forest to the view as well.
//!
//! Seam review (M1.6): of the two mirror seams, the one at the plate's
//! *left* edge doubles a tall tree into an obvious symmetric shape, while
//! the *right*-edge seam is unobtrusive. Parallax is therefore kept small
//! ([`FOREST_PARALLAX`] = 0.12) and phased ([`FOREST_PHASE`]) so that over
//! the whole tutorial camera range only the right-edge seam ever scrolls
//! into view (unit-tested below). Real parallax needs wider/tileable plates.

use bevy::prelude::*;

use crate::ArtHandles;
use crate::{VIEW_HEIGHT, VIEW_WIDTH};

/// Backdrop plate size in texels; drawn at 1 unit per texel (legacy art
/// density, 2×2 render pixels per art pixel).
pub const PLATE_W: f32 = 480.0;
pub const PLATE_H: f32 = 270.0;
/// How far the forest plate's bottom sits *below* the view bottom. The
/// plate is taller than the 180-unit view; sinking it keeps the tree line
/// at ~58% of the view height so the sky plate's mountains stay visible.
/// The hidden base is behind the terrain (and the plate still reaches below
/// the view in open pits, so no gap can appear).
pub const FOREST_SINK: f32 = 45.0;
use crate::view::MainCamera;

pub const SKY_PATH: &str = "environment/windwood/sky.png";
pub const FOREST_PATH: &str = "environment/windwood/forest.png";

/// Fraction of camera motion the forest follows *relative to the view*
/// (0 = locked to the screen, 1 = fixed in the world).
pub const FOREST_PARALLAX: f32 = 0.12;
/// Plate-space offset (px) of the strip when the camera is at its leftmost
/// position; keeps the visible window clear of the left-edge seam.
pub const FOREST_PHASE: f32 = 64.0;

const Z_SKY: f32 = -100.0;
const Z_FOREST: f32 = -90.0;

#[derive(Component)]
pub struct SkyPlate;

/// Forest copy `k` (0..=2) of the mirrored strip.
#[derive(Component)]
pub struct ForestPlate(pub i32);

/// Leftmost camera x of the current level (forest scroll origin).
#[derive(Resource, Clone, Copy)]
pub struct ForestOrigin(pub f32);

/// Leftmost camera center for a level (view clamped to its bounds).
pub fn leftmost_camera_x(level: &game_core::Level) -> f32 {
    crate::view::camera_bounds(level).left() + VIEW_WIDTH * 0.5
}

/// Plate-space position of the view's left edge (period 960 = normal plate
/// followed by its mirror).
pub fn forest_local(camera_x: f32, origin_x: f32) -> f32 {
    let scroll = ((camera_x - origin_x) * FOREST_PARALLAX).round() + FOREST_PHASE;
    scroll.rem_euclid(2.0 * PLATE_W)
}

/// Horizontal placement of forest copy `k` for a camera at `camera_x`.
///
/// Returns (left edge of the copy relative to the view's left edge, whether
/// the copy is mirrored). The pattern repeats every two plates
/// (normal + mirrored), so copies 0..=2 always cover the 480 px view.
pub fn forest_copy(camera_x: f32, origin_x: f32, k: i32) -> (f32, bool) {
    let local = forest_local(camera_x, origin_x);
    (k as f32 * PLATE_W - local, k.rem_euclid(2) == 1)
}

pub fn spawn_backdrop(
    mut commands: Commands,
    assets: Res<AssetServer>,
    sim: Res<crate::GameSim>,
    mut art: ResMut<ArtHandles>,
) {
    commands.insert_resource(ForestOrigin(leftmost_camera_x(&sim.0.level)));
    let sky: Handle<Image> = assets.load(SKY_PATH);
    let forest: Handle<Image> = assets.load(FOREST_PATH);
    art.0.push(sky.clone().untyped());
    art.0.push(forest.clone().untyped());
    let village = sim.0.level.name == "chapter_ii";
    commands.spawn((
        DespawnOnExit(crate::AppState::InGame),
        SkyPlate,
        Sprite {
            color: if village {
                Color::srgb(0.48, 0.56, 0.74)
            } else {
                Color::WHITE
            },
            ..Sprite::from_image(sky)
        },
        Transform::from_xyz(0.0, 0.0, Z_SKY),
    ));
    for k in 0..=2 {
        commands.spawn((
            DespawnOnExit(crate::AppState::InGame),
            ForestPlate(k),
            Sprite {
                color: if village {
                    Color::srgb(0.62, 0.71, 0.84)
                } else {
                    Color::WHITE
                },
                ..Sprite::from_image(forest.clone())
            },
            Transform::from_xyz(0.0, 0.0, Z_FOREST),
        ));
    }
}

type CameraQ<'w, 's> =
    Query<'w, 's, &'static Transform, (With<MainCamera>, Without<SkyPlate>, Without<ForestPlate>)>;

/// Runs after the camera moved: keep plates aligned with the (snapped) view.
pub fn follow_backdrop(
    camera: CameraQ,
    origin: Res<ForestOrigin>,
    mut sky: Query<&mut Transform, (With<SkyPlate>, Without<ForestPlate>)>,
    mut forest: Query<(&ForestPlate, &mut Transform, &mut Sprite), Without<SkyPlate>>,
) {
    let Ok(cam) = camera.single() else {
        return;
    };
    let c = cam.translation;
    if let Ok(mut t) = sky.single_mut() {
        // Plate (480×270 units) is larger than the 320×180 view: center it
        // horizontally and align its *top* to the view top (sun, peaks).
        t.translation.x = c.x;
        t.translation.y = c.y + VIEW_HEIGHT * 0.5 - PLATE_H * 0.5;
    }
    let view_left = c.x - VIEW_WIDTH * 0.5;
    for (plate, mut t, mut sprite) in &mut forest {
        let (left, mirrored) = forest_copy(c.x, origin.0, plate.0);
        t.translation.x = view_left + left + PLATE_W * 0.5;
        // Plate bottom FOREST_SINK units below the view bottom.
        t.translation.y = c.y - VIEW_HEIGHT * 0.5 - FOREST_SINK + PLATE_H * 0.5;
        if sprite.flip_x != mirrored {
            sprite.flip_x = mirrored;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three copies must tile [0, 480) of the view with no gap/overlap.
    fn covered(camera_x: f32) -> bool {
        let mut spans: Vec<(f32, f32)> = (0..=2)
            .map(|k| {
                let (l, _) = forest_copy(camera_x, 0.0, k);
                (l, l + PLATE_W)
            })
            .collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let contiguous = spans.windows(2).all(|w| w[0].1 == w[1].0);
        let first = spans[0].0;
        let last = spans[2].1;
        contiguous && first <= 0.0 && last >= VIEW_WIDTH
    }

    #[test]
    fn forest_copies_always_cover_the_view() {
        for i in -400..4000 {
            let x = i as f32 * 1.37;
            assert!(covered(x), "gap at camera x {x}");
        }
    }

    #[test]
    fn neighbouring_copies_alternate_mirroring() {
        for x in [0.0, 123.0, 2000.0, -50.0] {
            let m: Vec<bool> = (0..=2).map(|k| forest_copy(x, 0.0, k).1).collect();
            assert_eq!(m, vec![false, true, false]);
        }
    }

    #[test]
    fn copies_land_on_whole_pixels() {
        for i in 0..500 {
            let (l, _) = forest_copy(i as f32 * 0.731, 0.0, 1);
            assert_eq!(l.fract(), 0.0);
        }
    }

    #[test]
    fn mirrored_seam_continuity() {
        // A plate and its mirror image meet at a shared edge column: the
        // last column of the normal plate equals the first column of the
        // mirrored one (column 479 on both sides), so no hard seam exists.
        let (left0, m0) = forest_copy(0.0, 0.0, 0);
        let (left1, m1) = forest_copy(0.0, 0.0, 1);
        assert!(!m0 && m1);
        assert_eq!(left1 - left0, PLATE_W);
    }

    #[test]
    fn tutorial_never_shows_the_left_edge_seam() {
        // Over the whole camera range of the tutorial, the visible plate
        // window [local, local + view width] stays strictly inside (0, 960): the
        // only seam that can appear is the unobtrusive one at 480.
        let level = game_core::tutorial_level();
        let b = crate::view::camera_bounds(&level);
        let lo = leftmost_camera_x(&level);
        let hi = b.right() - VIEW_WIDTH * 0.5;
        assert!(hi > lo);
        let mut x = lo;
        while x <= hi {
            let local = forest_local(x, lo);
            assert!(local > 0.0 && local + VIEW_WIDTH < 2.0 * PLATE_W, "x {x}");
            x += 0.5;
        }
    }

    #[test]
    fn plates_always_cover_the_view_vertically() {
        // Sky: top-aligned, taller than the view.
        const { assert!(PLATE_H >= VIEW_HEIGHT) };
        // Forest: bottom below the view bottom, top above the view top.
        let bottom = -FOREST_SINK;
        let top = bottom + PLATE_H;
        assert!(bottom <= 0.0 && top >= VIEW_HEIGHT);
        // Horizontal: copies are wider than the view.
        const { assert!(PLATE_W >= VIEW_WIDTH) };
    }
}

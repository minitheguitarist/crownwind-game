use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use std::path::PathBuf;

const SETS: [&str; 4] = [
    "A_stylized_jrpg",
    "B_medieval_fantasy",
    "C_crownwind_signature",
    "Referans",
];
const PARTS: [&str; 10] = [
    "mountains",
    "forest",
    "house",
    "ground",
    "road",
    "flora",
    "decor",
    "prince",
    "rowan",
    "borin",
];
const BASE: &str = "prototypes/art_direction";
fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

#[derive(Resource)]
struct Review {
    set: usize,
    view: usize,
    refresh: bool,
    snapshot: bool,
    batch: bool,
}

#[derive(Component)]
struct Piece;

fn main() {
    App::new()
        .insert_resource(Review {
            set: 3,
            view: 0,
            refresh: true,
            snapshot: std::env::args().any(|a| a == "--capture-reference"),
            batch: std::env::args().any(|a| a == "--capture-reference"),
        })
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(AssetPlugin {
                    file_path: assets().display().to_string(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: (1280, 720).into(),
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, |mut c: Commands| {
            c.spawn(Camera2d);
        })
        .add_systems(Update, (input, draw, capture).chain())
        .run();
}

fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<Review>,
    mut window: Single<&mut Window>,
) {
    for (i, key) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ]
    .into_iter()
    .enumerate()
    {
        if keys.just_pressed(key) {
            if i < 3
                && !PARTS.iter().all(|part| {
                    assets()
                        .join(BASE)
                        .join(SETS[i])
                        .join(format!("{part}.png"))
                        .is_file()
                })
            {
                window.title = format!(
                    "{} • PixelLab varlıkları bekleniyor • Görünen: {}",
                    SETS[i], SETS[state.set]
                );
                continue;
            }
            state.set = i;
            state.refresh = true;
        }
    }
    if keys.just_pressed(KeyCode::Tab) {
        state.view = (state.view + 1) % 4;
        state.refresh = true;
    }
    if keys.just_pressed(KeyCode::F12) {
        state.snapshot = true;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut c: Commands,
    server: Res<AssetServer>,
    mut state: ResMut<Review>,
    old: Query<Entity, With<Piece>>,
    cam: Single<(&mut Projection, &mut Transform), With<Camera2d>>,
    mut window: Single<&mut Window>,
) {
    if !state.refresh {
        return;
    }
    state.refresh = false;
    for e in &old {
        c.entity(e).despawn();
    }
    let (mut projection, mut camera) = cam.into_inner();
    let (zoom, x, y, label) = match state.view {
        1 => (2., -56., -42., "Karakter"),
        2 => (1.5, 90., -5., "Ev"),
        3 => (1., 0., 0., "Çevre"),
        _ => (1., 0., 0., "Normal"),
    };
    if let Projection::Orthographic(p) = &mut *projection {
        p.scale = 0.5 / zoom;
    }
    camera.translation.x = x;
    camera.translation.y = y;
    window.title = format!(
        "Crownwind • {} • {}   |   1–4 seçim   Tab görünüm   F12 çekim",
        SETS[state.set], label
    );
    let mut sprite =
        |path: String, rect: Option<Rect>, size: Vec2, x: f32, y: f32, z: f32, color: Color| {
            c.spawn((
                Piece,
                Sprite {
                    image: server.load(path),
                    rect,
                    custom_size: Some(size),
                    color,
                    ..default()
                },
                Transform::from_xyz(x, y, z),
            ));
        };
    let reference = state.set == 3;
    let src = |idx: usize, original: &str| {
        if reference {
            original.to_string()
        } else {
            format!("{BASE}/{}/{}.png", SETS[state.set], PARTS[idx])
        }
    };
    let white = Color::WHITE;
    let terrain = "environment/windwood/tiles.png";
    let tile = |i: u32| Some(Rect::new((i * 16) as f32, 0., ((i + 1) * 16) as f32, 16.));
    for (idx, name, tint, y) in [
        (0, "sky", Color::srgb(0.48, 0.56, 0.74), -90.),
        (1, "forest", Color::srgb(0.62, 0.71, 0.84), 0.),
    ] {
        sprite(
            src(idx, &format!("environment/windwood/{name}.png")),
            None,
            if reference {
                Vec2::new(960., 540.)
            } else {
                Vec2::new(640., 360.)
            },
            0.,
            if reference { y } else { 0. },
            idx as f32,
            if reference { tint } else { white },
        );
    }
    sprite(
        src(2, "environment/ashbrook/cottage.png"),
        None,
        Vec2::new(292., 190.),
        130.,
        -14.,
        2.,
        white,
    );
    for column in 0..20 {
        for row in 0..3 {
            let surface = row == 0;
            let idx = if surface { 4 } else { 3 };
            let variant = if surface { 0 } else { 1 + (column + row) % 2 };
            sprite(
                src(idx, terrain),
                if reference { tile(variant) } else { None },
                Vec2::splat(32.),
                -304. + column as f32 * 32.,
                -116. - row as f32 * 32.,
                3.,
                white,
            );
        }
    }
    for (idx, col, t) in [(5, 1, 7), (6, 7, 8), (5, 17, 7), (6, 19, 9)] {
        sprite(
            src(idx, terrain),
            if reference { tile(t) } else { None },
            Vec2::splat(32.),
            -304. + col as f32 * 32.,
            -84.,
            4.,
            white,
        );
    }
    if state.view != 3 {
        for (i, name, x) in [
            (7, "characters/prince_m3.png", -174.),
            (8, "environment/ashbrook/rowan-actor.png", -72.),
            (9, "environment/ashbrook/borin-actor.png", 32.),
        ] {
            sprite(
                src(i, name),
                if reference {
                    Some(Rect::new(0., 0., 96., 96.))
                } else {
                    None
                },
                Vec2::splat(96.),
                x,
                -52.,
                5.,
                white,
            );
        }
    }
}

fn capture(
    mut c: Commands,
    mut state: ResMut<Review>,
    server: Res<AssetServer>,
    pieces: Query<&Sprite, With<Piece>>,
    time: Res<Time>,
    mut warmup: Local<f32>,
) {
    if state.snapshot
        && !pieces.is_empty()
        && pieces
            .iter()
            .all(|s| server.is_loaded_with_dependencies(s.image.id()))
    {
        *warmup += time.delta_secs();
        if *warmup < 3.0 {
            return;
        }
        *warmup = 0.;
        state.snapshot = false;
        let path = assets()
            .join(BASE)
            .join("captures")
            .join(format!("{}-{}.png", SETS[state.set], state.view));
        c.spawn(Screenshot::primary_window())
            .observe(save_to_disk(path))
            .observe(
                |_: On<ScreenshotCaptured>,
                 mut state: ResMut<Review>,
                 mut exit: MessageWriter<AppExit>| {
                    if state.batch {
                        if state.view == 3 {
                            exit.write(AppExit::Success);
                        } else {
                            state.view += 1;
                            state.refresh = true;
                            state.snapshot = true;
                        }
                    }
                },
            );
    }
}

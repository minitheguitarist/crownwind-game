//! Display render-loop throughput over half-second windows of real time.
use crate::settings::Settings;
use bevy::prelude::*;

#[derive(Component, Default)]
pub struct FpsCounter {
    seconds: f64,
    frames: u32,
}

pub fn spawn(mut commands: Commands) {
    commands.spawn((
        FpsCounter::default(),
        Text::new("FPS --"),
        TextFont::from_font_size(14.),
        TextColor(Color::srgb_u8(248, 229, 198)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.),
            right: Val::Px(10.),
            padding: UiRect::axes(Val::Px(8.), Val::Px(4.)),
            border_radius: BorderRadius::all(Val::Px(3.)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.09, 0.07, 0.12, 0.82)),
        Pickable::IGNORE,
        GlobalZIndex(200),
        Visibility::Hidden,
    ));
}

pub fn update(
    settings: Res<Settings>,
    time: Res<Time<Real>>,
    counter: Single<(&mut Text, &mut Visibility, &mut FpsCounter)>,
) {
    let (mut text, mut visibility, mut sample) = counter.into_inner();
    if !settings.fps_counter {
        if *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
            *sample = FpsCounter::default();
            text.0 = "FPS --".into();
        }
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    sample.seconds += time.delta_secs_f64();
    sample.frames += 1;
    if sample.seconds >= 0.5 {
        text.0 = format!("FPS {:.0}", f64::from(sample.frames) / sample.seconds);
        *sample = FpsCounter::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn toggle_shows_measured_frames_and_clears_old_sample() {
        let mut app = App::new();
        app.init_resource::<Settings>()
            .init_resource::<Time<Real>>()
            .add_systems(Startup, spawn)
            .add_systems(Update, update);
        app.update();
        let entity = app
            .world_mut()
            .query_filtered::<Entity, With<FpsCounter>>()
            .single(app.world())
            .unwrap();
        assert_eq!(
            app.world().get::<Visibility>(entity),
            Some(&Visibility::Hidden)
        );
        app.world_mut().resource_mut::<Settings>().fps_counter = true;
        for _ in 0..25 {
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(Duration::from_millis(20));
            app.update();
        }
        assert_eq!(app.world().get::<Text>(entity).unwrap().0, "FPS 50");
        assert_eq!(
            app.world().get::<Visibility>(entity),
            Some(&Visibility::Inherited)
        );
        app.world_mut().resource_mut::<Settings>().fps_counter = false;
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(entity),
            Some(&Visibility::Hidden)
        );
        assert_eq!(app.world().get::<Text>(entity).unwrap().0, "FPS --");
    }
}

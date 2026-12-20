//! Shared staging for the portrait bars used by the opening and NPC scenes.
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Prince,
    Guest,
}

impl Side {
    pub(crate) fn colors(self) -> (Color, Color, Color, Color) {
        match self {
            Self::Prince => (
                Color::srgb_u8(32, 54, 56),
                Color::srgb_u8(132, 148, 122),
                Color::srgb_u8(237, 202, 135),
                Color::srgb_u8(255, 240, 216),
            ),
            Self::Guest => (
                Color::srgb_u8(239, 225, 194),
                Color::srgb_u8(151, 113, 77),
                Color::srgb_u8(112, 65, 45),
                Color::srgb_u8(65, 43, 36),
            ),
        }
    }

    pub(crate) fn panel(self, top: f32) -> Node {
        let (left, right, pad_left, pad_right) = match self {
            Self::Prince => (34., 0., 64., 12.),
            Self::Guest => (0., 34., 14., 64.),
        };
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            right: Val::Px(right),
            top: Val::Px(top),
            bottom: Val::ZERO,
            padding: UiRect::new(
                Val::Px(pad_left),
                Val::Px(pad_right),
                Val::Px(6.),
                Val::Px(6.),
            ),
            border: UiRect::all(Val::Px(1.)),
            border_radius: BorderRadius::all(Val::Px(4.)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.),
            ..default()
        }
    }

    pub(crate) fn portrait(self) -> Node {
        Node {
            position_type: PositionType::Absolute,
            right: if self == Self::Guest {
                Val::ZERO
            } else {
                Val::Auto
            },
            left: if self == Self::Prince {
                Val::ZERO
            } else {
                Val::Auto
            },
            width: Val::Px(88.),
            height: Val::Px(88.),
            ..default()
        }
    }
}

use crate::warrior::{Speed, WarriorPositionState, WarriorPositionStateTransition};
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

/// Downward acceleration used by the character controller, in world units/s².
pub const GRAVITY: f32 = 9810.0;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<CharacterController>().add_systems(
            Update,
            (apply_character_output, player_controls).chain(),
        );
    }
}

#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct Player;

/// State driven by the character controller. Rapier's
/// `KinematicCharacterController` consumes `velocity` through
/// `KinematicCharacterController::translation` every frame.
#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct CharacterController {
    pub velocity: Vec2,
    pub grounded: bool,
}

/// Reads the result of the previous physics step.
fn apply_character_output(
    mut players: Query<
        (&mut CharacterController, Option<&KinematicCharacterControllerOutput>),
        With<Player>,
    >,
) {
    for (mut controller, output) in &mut players {
        controller.grounded = output.map(|output| output.grounded).unwrap_or(false);
    }
}

fn player_controls(
    mut player: Query<
        (
            &Speed,
            &mut CharacterController,
            &mut WarriorPositionState,
            &mut WarriorPositionStateTransition,
            &mut KinematicCharacterController,
        ),
        With<Player>,
    >,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let Ok((speeds, mut controller, mut position_state, mut position_transition, mut kcc)) =
        player.single_mut()
    else {
        return;
    };

    let dt = time.delta_secs();

    let left = keyboard.pressed(KeyCode::KeyA);
    let right = keyboard.pressed(KeyCode::KeyD);
    let jump = keyboard.pressed(KeyCode::KeyW);
    let crouch = keyboard.pressed(KeyCode::KeyS);

    let direction = (right as i8 - left as i8) as f32;
    controller.velocity.x = direction * speeds.walk;

    if jump && controller.grounded {
        // v² = 2 * g * h
        controller.velocity.y = (2. * GRAVITY * speeds.jump_height).sqrt();
        controller.grounded = false;
    }

    if controller.grounded {
        // Keep a small downward velocity so the controller stays attached to the floor.
        if controller.velocity.y <= 0. {
            controller.velocity.y = -1.;
        }
    } else {
        controller.velocity.y -= GRAVITY * dt;
    }

    let next_state = if !controller.grounded {
        WarriorPositionState::Jumping
    } else if crouch {
        WarriorPositionState::Crouching
    } else if direction != 0. {
        WarriorPositionState::Walking
    } else {
        WarriorPositionState::Idle
    };

    set_position_state(&mut position_state, &mut position_transition, next_state);

    kcc.translation = Some(controller.velocity * dt);
}

fn set_position_state(
    position_state: &mut WarriorPositionState,
    position_transition: &mut WarriorPositionStateTransition,
    next_state: WarriorPositionState,
) {
    if *position_state != next_state {
        position_transition.previous = position_state.clone();
        *position_state = next_state;
    }
}

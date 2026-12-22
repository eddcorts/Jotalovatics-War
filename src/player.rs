use crate::warrior::{Speed, WarriorPositionState, WarriorPositionStateTransition};
use avian2d::{math::*, prelude::*};
use bevy::prelude::*;

/// Downward acceleration used by the character controller, in world units/s².
pub const GRAVITY: f32 = 9810.0;
const GROUND_PROBE_DISTANCE: f32 = 4.0;
const GROUND_NORMAL_MIN_Y: f32 = 0.2;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<CharacterController>()
            .add_systems(Update, player_controls);
    }
}

#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct Player;

/// State driven by the character controller. Avian's `MoveAndSlide` consumes
/// `velocity` every frame and returns the resulting position and velocity.
#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct CharacterController {
    pub velocity: Vec2,
    pub grounded: bool,
}

pub(super) fn player_controls(
    mut player: Query<
        (
            Entity,
            &Speed,
            &mut CharacterController,
            &mut WarriorPositionState,
            &mut WarriorPositionStateTransition,
            &mut Transform,
            &Collider,
        ),
        With<Player>,
    >,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    move_and_slide: MoveAndSlide,
) {
    let Ok((
        entity,
        speeds,
        mut controller,
        mut position_state,
        mut position_transition,
        mut transform,
        collider,
    )) = player.single_mut()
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

    let move_config = MoveAndSlideConfig::default();
    let filter = SpatialQueryFilter::from_excluded_entities([entity]);

    let output = move_and_slide.move_and_slide(
        collider,
        transform.translation.xy().real(),
        Rotation::from(transform.rotation),
        controller.velocity,
        time.delta(),
        &move_config,
        &filter,
        |_| MoveAndSlideHitResponse::Accept,
    );

    transform.translation = output.position.f32().extend(transform.translation.z);
    controller.velocity = output.projected_velocity;

    // Probe downward separately to determine whether the character is grounded.
    let ground_hit = move_and_slide.cast_move(
        collider,
        output.position,
        Rotation::from(transform.rotation),
        Vec2::NEG_Y * GROUND_PROBE_DISTANCE,
        0.0,
        &filter,
    );

    if let Some(hit) = ground_hit {
        controller.grounded = hit.normal1.y > GROUND_NORMAL_MIN_Y
    }

    if controller.grounded && controller.velocity.y < 0. {
        controller.velocity.y = -1.;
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
}

fn set_position_state(
    position_state: &mut Mut<WarriorPositionState>,
    position_transition: &mut Mut<WarriorPositionStateTransition>,
    next_state: WarriorPositionState,
) {
    let previous = (**position_state).clone();

    // `set_if_neq` doesnt trigger bevy's changes detection when the value is the same
    if position_state.set_if_neq(next_state) {
        position_transition.previous = previous;
    }
}

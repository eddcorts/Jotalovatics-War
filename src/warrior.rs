use crate::assets::{WarriorAssets, WARRIOR_IN_GAME_SPRITE_SIZE};
use crate::logging::create_logger;
use crate::player::{player_controls, CharacterController, Player};
use crate::scenery::FLOOR_HEIGHT;
use crate::{HALF_WINDOW_HEIGHT, WINDOW_WIDTH};
use avian2d::prelude::*;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;

mod attack;
mod hitbox;
mod sprites;
mod states;
mod stats;

pub use self::{attack::*, hitbox::*, sprites::*, states::*, stats::*};

create_logger!(log, "warrior_logs");

pub struct WarriorPlugin;

impl Plugin for WarriorPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<UpdateWarriorHitbox>()
            .add_message::<AttackHit>()
            .register_type::<DamagedState>()
            .register_type::<WarriorPositionState>()
            .register_type::<WarriorPositionStateTransition>()
            .register_type::<FacingPosition>()
            .register_type::<WarriorKind>()
            .register_type::<Speed>()
            .register_type::<SpriteAnimationTimer>()
            .register_type::<Attack>()
            .register_type::<AttackParty>()
            .register_type::<DamagedTimer>()
            .add_systems(Startup, (spawn_warrior, tmp_spawn_fixed_attack))
            .add_systems(
                Update,
                (
                    update_warriors_sprites.after(player_controls),
                    update_warriors_hitbox_listener
                        .run_if(on_message::<UpdateWarriorHitbox>)
                        .after(update_warriors_sprites),
                    attack_collides_player,
                    attack_hits
                        .run_if(on_message::<AttackHit>)
                        .after(attack_collides_player),
                    damage_timer_finished.run_if(on_message::<StateTimerFinished<DamagedTimer>>),
                ),
            )
            .register_state_timer_systems();
    }
}

#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct Warrior;

pub fn spawn_warrior_bundle<'w, 's, 'a>(
    commands: &'a mut Commands<'w, 's>,
    entity_name: Option<&'static str>,
    selected_warrior: WarriorKind,
    warrior_assets: Res<WarriorAssets>,
    player: Option<Player>,
) -> EntityCommands<'a> {
    let entity_name = entity_name.unwrap_or("Warrior");
    log!(
        info,
        "Spawning warrior {entity_name} {selected_warrior:?} {player:?}"
    );

    let default_position_state = WarriorPositionState::default();
    let hitbox = default_position_state.get_position_hitbox();

    let mut warrior_commands = commands.spawn((
        Warrior,
        selected_warrior,
        default_position_state,
        WarriorPositionStateTransition::default(),
        Speed {
            walk: 250.,
            jump_height: WARRIOR_IN_GAME_SPRITE_SIZE.y / 1.5,
        },
        DamagedState::None,
        FacingPosition::default(),
        Transform::from_xyz(
            -WINDOW_WIDTH / 3.,
            -HALF_WINDOW_HEIGHT + FLOOR_HEIGHT + WARRIOR_IN_GAME_SPRITE_SIZE.y / 2. + 40.,
            0.,
        ),
        // physics
        RigidBody::Kinematic,
        Collider::rectangle(hitbox.0 * 2., hitbox.1 * 2.),
        LockedAxes::ROTATION_LOCKED,
        CustomPositionIntegration,
        CollidingEntities::default(),
        CharacterController::default(),
        Visibility::Visible,
    ));

    warrior_commands.with_children(|parent| {
        parent.spawn((
            WarriorSprite,
            Visibility::Inherited,
            Sprite {
                image: warrior_assets.jotaile_sprites.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: warrior_assets.jotaile_layout.clone(),
                    index: 0,
                }),
                custom_size: Some(WARRIOR_IN_GAME_SPRITE_SIZE),
                ..default()
            },
            SpriteAnimationTimer {
                timer: Timer::from_seconds(0.75, TimerMode::Repeating),
            },
        ));
    });

    //* empty sprite spawn because it forces the real sprite to be rendered for some reason
    warrior_commands.with_children(|parent| {
        // parent.spawn(SpriteBundle::default());
        parent.spawn_empty();
    });

    if let Some(player_component) = player {
        warrior_commands.insert(player_component);
    }

    warrior_commands.insert(Name::new(entity_name));

    warrior_commands
}

pub fn spawn_warrior(mut commands: Commands, warrior_assets: Res<WarriorAssets>) {
    let selected_warrior = WarriorKind::Jotaile;

    spawn_warrior_bundle(
        &mut commands,
        Some("Jotaile"),
        selected_warrior,
        warrior_assets,
        Some(Player),
    );
}

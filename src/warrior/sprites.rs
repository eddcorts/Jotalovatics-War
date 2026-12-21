use bevy::prelude::*;

use crate::{assets::IncrementSpriteIndex, logging::create_logger};

use super::{DamagedState, UpdateWarriorHitbox, Warrior, WarriorPositionState};

#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct WarriorSprite;

#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct SpriteAnimationTimer {
    pub timer: Timer,
}

create_logger!(log, "sprites_logs");

pub fn update_warriors_sprites(
    mut animated_sprites: Query<
        (&ChildOf, &mut SpriteAnimationTimer, &mut Sprite),
        With<WarriorSprite>,
    >,
    query_parent_sprite_owner: Query<
        (Entity, Ref<WarriorPositionState>, &DamagedState),
        With<Warrior>,
    >,
    time: Res<Time>,
    mut update_hitbox_event: MessageWriter<UpdateWarriorHitbox>,
) {
    for (
        //
        child_of,
        mut sprite_animation_timer,
        mut sprite,
    ) in &mut animated_sprites
    {
        let Ok((
            //
            entity,
            position_state,
            damaged_state,
        )) = query_parent_sprite_owner.get(child_of.parent())
        else {
            continue;
        };

        let changed_position_state = position_state.is_changed();

        if changed_position_state {
            sprite_animation_timer.timer.reset();
            update_hitbox_event.write(UpdateWarriorHitbox {
                warrior_entity: entity,
                position_state: (*position_state).clone(),
            });
        }

        sprite_animation_timer.timer.tick(time.delta());

        if changed_position_state || sprite_animation_timer.timer.just_finished() {
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                log!(
                    info,
                    "Updating sprite in {position_state:?} {damaged_state:?}"
                );

                atlas.update_sprite_idx(&position_state, damaged_state);
            } else {
                log!(
                    info,
                    "No mutable texture atlas was gotten to update the entity {entity} sprite"
                )
            }
        }
    }
}

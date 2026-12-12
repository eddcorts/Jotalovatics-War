use bevy::prelude::*;

use crate::assets::IncrementSpriteIndex;

use super::{DamagedState, UpdateWarriorHitbox, Warrior, WarriorPositionState};

#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct WarriorSprite;

#[derive(Debug, Component, Reflect, Default)]
#[reflect(Component)]
pub struct SpriteAnimationTimer {
    pub timer: Timer,
}

pub fn update_warriors_sprites(
    mut animated_sprites: Query<
        (
            Entity,
            &mut SpriteAnimationTimer,
            Ref<WarriorPositionState>,
            &DamagedState,
            &mut Sprite,
        ),
        With<Warrior>,
    >,
    time: Res<Time>,
    mut update_hitbox_event: MessageWriter<UpdateWarriorHitbox>,
) {
    for (
        //
        entity,
        mut sprite_animation_timer,
        position_state,
        damaged_state,
        mut sprite,
    ) in &mut animated_sprites
    {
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
                atlas.update_sprite_idx(&position_state, damaged_state);
            }
        }
    }
}

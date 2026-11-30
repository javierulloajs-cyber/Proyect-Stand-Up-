use crate::*;

pub fn gameover_init(world: &mut World, recursos: &recursos::Recursos, camara2d: &mut Camera2D) {
    world.clear();
    camara2d.target = Vec2::ZERO;

    world.spawn((
        Position(Vec2::ZERO),
        Hitbox(vec2(100.0, 100.0)),
        FormaSimple
    ));
}
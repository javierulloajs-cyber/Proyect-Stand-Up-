use macroquad::experimental::animation::AnimatedSprite;

use crate::*;

/*
    Tarea:
    Animar el lado negro, y a ambos personajes, y crear los dialogos.
*/

pub fn menu_init(game: &mut GameManager) {
    game.world.clear();
    game.camara2d.target = Vec2::ZERO;

    let hitbox = vec2(200.0, 90.0);
    let aligned = game.camara2d.target - (hitbox / 2.0);

    game.world.spawn((
        Position(aligned),
        Hitbox(hitbox),
        FormaSimple,
        Boton("play".to_string())
    ));

    let alignedtwo = vec2(aligned.x, aligned.y + (hitbox.y + 8.0));
    game.world.spawn((
        Position(alignedtwo),
        Hitbox(hitbox),
        FormaSimple,
        Boton("quit".to_string())
    ));
}

pub fn menu_update(game: &mut GameManager) {
    sistemas::sistema_botones(&game.world, &game.camara2d, &mut game.scene);
}

pub fn gameover_init(game: &mut GameManager) {
    game.world.clear();
    game.puntaje_global = 0;

    game.camara2d.target = Vec2::ZERO;

    let hitbox = vec2(200.0, 90.0);
    let aligned = game.camara2d.target - (hitbox / 2.0);

    game.world.spawn((
        Position(aligned),
        Hitbox(hitbox),
        FormaSimple,
        Boton("play".to_string())
    ));

    let alignedtwo = vec2(aligned.x, aligned.y + (hitbox.y + 8.0));
    game.world.spawn((
        Position(alignedtwo),
        Hitbox(hitbox),
        FormaSimple,
        Boton("menu".to_string())
    ));
}

pub fn gameover_update(world: &World, camara2d: &mut Camera2D, scene: &mut Scene) {
    sistemas::sistema_botones(world, &camara2d, scene);
}

pub fn act2_init(game: &mut GameManager) {
    let (jugador_pos, jugador_hitbox) = game
        .world
        .query::<(&Position, &Hitbox)>()
        .with::<&Jugador>()
        .iter()
        .map(|(a, b) | { (a.0, b.0) })
        .next()
        .unwrap_or_else(|| (Vec2::ZERO, Vec2::ZERO));

    let jugador_center = jugador_pos + (jugador_hitbox / 2.0);

    let scene_center = game.camara2d.target;

    game.camara2d.target = Vec2::ZERO;

    // elementos de fondo
    game.world.spawn((
        Position(vec2(-VIRTUAL_WIDTH as f32 / 2.0, -VIRTUAL_HEIGHT as f32 / 2.0)),
        Hitbox(vec2(VIRTUAL_WIDTH as f32, VIRTUAL_HEIGHT as f32)),
        FormaSimple(WHITE)
    ));
    // animables de fondo
    game.world.spawn((
        Position(vec2(-VIRTUAL_WIDTH as f32 * 2.0, -VIRTUAL_HEIGHT as f32 / 2.0)),
        Hitbox(vec2(VIRTUAL_WIDTH as f32, VIRTUAL_HEIGHT as f32)),
        FormaSimple(BLACK),
        EntidadAnimable("Masa oscura".to_string())
    ));
    game.world.spawn((
        Position(vec2(scene_center.x, 200.0)),
        Hitbox(vec2(VIRTUAL_WIDTH as f32, 8.0)),
        FormaSimple(BLACK),
        EntidadAnimable("suelo oscuro".to_string())
    ));


    // Entidades de animación principal

    game.world.spawn((
        Position(vec2(200.0, 130.0)),
        game.recursos.player_sheet_black.clone(),
        game.recursos.player_animatedsprite.clone(),
        SpriteData::default(),
        EntidadAnimable("Jugador black".to_string())
    ));
    game.world.spawn((
        Position(vec2(-200.0 * 4.0, 130.0)),
        game.recursos.player_sheet_white.clone(),
        game.recursos.player_animatedsprite.clone(),
        SpriteData::default(),
        EntidadAnimable("Jugador white".to_string())
    ));
}

pub fn act2_update(game: &mut GameManager) {
    for (position, sprite_data, animated_sprite)
    in game.world.query_mut::<(&mut Position, &mut SpriteData, &mut AnimatedSprite)>()
    .with::<&EntidadAnimable>() {
        animated_sprite.update();
    }
}

pub fn act2_draw(game: &GameManager) {
    for (forma_simple, position, hitbox)
    in &mut game.world.query::<(&FormaSimple, &Position, &Hitbox)>() {
        draw_rectangle(position.0.x, position.0.y, hitbox.0.x, hitbox.0.y, forma_simple.0);
    }

    for (position, texture, sprite_data, animated_sprite)
    in &mut game.world.query::<(&Position, &Texture2D, &SpriteData, &AnimatedSprite)>().with::<&EntidadAnimable>() {
        let rect = animated_sprite.frame().dest_size;
        let tam_dibujo = vec2(rect.x * 5.0, rect.y * 5.0);

        let draw_x = position.0.x - tam_dibujo.x * 0.5;
        let draw_y = position.0.y - tam_dibujo.y * 0.5;

        draw_texture_ex(
            &texture,
            draw_x + sprite_data.offset.x,
            draw_y + sprite_data.offset.y,
            WHITE,
            DrawTextureParams {
                source: Some(animated_sprite.frame().source_rect),
                dest_size: Some(vec2(rect.x * sprite_data.scale.x, rect.y * sprite_data.scale.y)),
                flip_x: sprite_data.is_flip,
                flip_y: sprite_data.is_flip_h,
                rotation: sprite_data.rotation,
                ..Default::default()
            },
        );
    }


    sistemas::draw_vignette(&game, 0.6, WHITE);
}

pub fn act3_init(game: &mut GameManager) {
    game.camara2d.target = Vec2::ZERO;
    game.world.clear();
    game.world.spawn((
        Position(vec2(0.0, 50.0)),
        Hitbox(vec2(70.0, 130.0)),
        Velocity(Vec2::ZERO),
        OnFloor(false),
        InvertirColor(false),
        Life(100.0),
        game.recursos.player_sheet_white.clone(),
        game.recursos.player_animatedsprite.clone(),
        SpriteData::default(),
        JugadorEstado::Idle,
        Jugador
    ));

    game.world.spawn((
        Position(vec2(0.0, 80.0)),
        Hitbox(vec2(70.0, 80.0)),
        OnFloor(false),
        game.recursos.sword_sprite.clone(),
        SpriteData::default(),
        Volar,
        Espada
    ));
}


pub fn act3_update(game: &mut GameManager) {
    sistemas::sis_actualizar(&mut game.world, &game.recursos, &mut game.camara2d, &mut game.scene, &mut game.puntaje_global);

    let jugador_pos = game.world.query::<(&Jugador, &Position)>().into_iter().map(|(_, pos)| { *pos }).next().expect("Sin jugador");

    // Cuenta los demonios
    let insuficientes_demonios  = game.world.query::<&Demonio>().iter().count() < 7;
    // Crea otro hasta que sea igual a 7
    if insuficientes_demonios {
        game.world.spawn((
            Position(vec2(jugador_pos.0.x - gen_range(0.0, 1000.0), -600.0)),
            MaxSpeed(gen_range(80.0, 150.0)),
            Hitbox(vec2(70.0, 140.0)),
            Velocity(Vec2::ZERO),
            OnFloor(false),
            InvertirColor(false),
            DisparoCadencia(gen_range(3.5, 5.0)),
            DisparoTimeDelay(gen_range(3.0, 5.0)),
            Life(100.0),
            game.recursos.player_sheet_white.clone(),
            game.recursos.player_animatedsprite.clone(),
            SpriteData::default(),
            Volar,
            Demonio
        ));
    }

    if game.puntaje_global >= 100 {
        game.scene = Scene::Act3(false);
    }
}
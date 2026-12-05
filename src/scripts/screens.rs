use macroquad::experimental::animation::AnimatedSprite;

use crate::*;

pub fn menu_init(game: &mut GameManager) {
    game.world.clear();
    game.camara2d.target = Vec2::ZERO;

    let hitbox = vec2(160.0, 90.0);
    let aligned = game.camara2d.target - (hitbox / 2.0);

    sistemas::crear_titulo(game, "Stand Up!", vec2(aligned.x - 40.0, -240.0), LIGHTGRAY, TextoEscala(50));

    let author = if game.idioma == "eng".to_string() {
        "A game by Ulises Game Dev"
    } else {
        "Un juego de Ulises Game dev"
    }.to_string();

    sistemas::crear_dialogo(game, author,vec2(aligned.x - 40.0, -200.0), LIGHTGRAY);

    // Botones de idioma
    let aligned_spanish = vec2(aligned.x - 30.0, aligned.y - (hitbox.y - 8.0));
    game.world.spawn((
        Position(aligned_spanish),
        Hitbox(vec2(80.0, 50.0)),
        FormaSimple(GREEN),
        game.recursos.botones_sheet.clone(),
        game.recursos.botones_animatedsprite.clone(),
        SpriteData { frame_inicial: 4, offset: vec2(0.0, 0.0), ..Default::default() }, // 0 es play
        Boton("spanish".to_string())
    ));

    let aligned_english = vec2(aligned.x + 90.0, aligned.y - (hitbox.y - 8.0));
    game.world.spawn((
        Position(aligned_english),
        Hitbox(vec2(80.0, 50.0)),
        FormaSimple(GREEN),
        game.recursos.botones_sheet.clone(),
        game.recursos.botones_animatedsprite.clone(),
        SpriteData { frame_inicial: 5, offset: vec2(0.0, 0.0), ..Default::default() }, // 0 es play
        Boton("english".to_string())
    ));

    // BOTONES PRINCIPALES
    game.world.spawn((
        Position(aligned),
        Hitbox(hitbox),
        FormaSimple(GREEN),
        game.recursos.botones_sheet.clone(),
        game.recursos.botones_animatedsprite.clone(),
        SpriteData { frame_inicial: 0, offset: vec2(-40.0, -20.0), scale: vec2(10.0, 10.0), ..Default::default() }, // 0 es play
        Boton("play".to_string())
    ));

    let alignedtwo = vec2(aligned.x, aligned.y + (hitbox.y + 10.0));
    game.world.spawn((
        Position(alignedtwo),
        Hitbox(hitbox),
        FormaSimple(GREEN),
        game.recursos.botones_sheet.clone(),
        game.recursos.botones_animatedsprite.clone(),
        SpriteData { frame_inicial: 3, offset: vec2(-40.0, -20.0), scale: vec2(10.0, 10.0), ..Default::default() }, // 3 es salir
        Boton("quit".to_string())
    ));
}

pub fn menu_update(game: &mut GameManager) {
    sistemas::sistema_botones(game);
}

pub fn gameover_init(game: &mut GameManager) {
    game.world.clear();
    game.puntaje_global = 0;

    game.camara2d.target = Vec2::ZERO;

    let hitbox = vec2(160.0, 90.0);
    let aligned = game.camara2d.target - (hitbox / 2.0);

    let tittle = if game.idioma == "eng".to_string() {
        "You lost"
    } else {
        "Perdiste"
    }.to_string();

    sistemas::crear_titulo(game, tittle, vec2(aligned.x - 40.0, -240.0), LIGHTGRAY, TextoEscala(50));

    let x_offset;
    let subttittle = if game.idioma == "eng".to_string() {
        x_offset = -40.0;
        "Try again! You can do it!"
    } else {
        x_offset = -60.0;
        "¡Vuelve a intentarlo!, ¡Tu puedes!"
    }.to_string();

    sistemas::crear_dialogo(game, subttittle,vec2(aligned.x + x_offset, -200.0), LIGHTGRAY);

    game.world.spawn((
        Position(aligned),
        Hitbox(hitbox),
        FormaSimple(GREEN),
        game.recursos.botones_sheet.clone(),
        game.recursos.botones_animatedsprite.clone(),
        SpriteData { frame_inicial: 1, offset: vec2(-40.0, -20.0), scale: vec2(10.0, 10.0), ..Default::default() }, // 1 es reiniciar
        Boton("play".to_string())
    ));

    let alignedtwo = vec2(aligned.x, aligned.y + (hitbox.y + 8.0));
    game.world.spawn((
        Position(alignedtwo),
        Hitbox(hitbox),
        FormaSimple(GREEN),
        game.recursos.botones_sheet.clone(),
        game.recursos.botones_animatedsprite.clone(),
        SpriteData { frame_inicial: 2, offset: vec2(-40.0, -20.0), scale: vec2(10.0, 10.0), ..Default::default() }, // 2 es menu
        Boton("menu".to_string())
    ));
}

pub fn gameover_update(game: &mut GameManager) {
    sistemas::sistema_botones(game);
}

pub fn act2_init(game: &mut GameManager) {
    game.world.clear();
    // Preparacion de dialogos
    *game
        .dialogos
        .entry("esp".to_string())
        .or_insert(Vec::new()) = [
            "...", // Negro
            "¿Por qué huyes?", // Blanco
            "Alla afuera no es mi lugar", // Negro
            "¿Por qué lo dices?", // Blanco
            "...", // Negro
            "¿La vida se puso díficil?", // Blanco
            "...", // Negro
            "...", // Blanco
            "No hay nada que pueda hacer", // Negro
            "¿Qué te hace pensar eso?", // Blanco
            "No sé cual es mi lugar", // Negro
            "...", // Blanco
            "Estoy vacío...", // Negro
            "Significa que tienes un lienzo por pintar", //Blanco
            "No comprendo...", // Negro
            "Claro que si. Las posibilidades son infinitas", // Blanco
            "¿Y si me quedo atras del resto?", // Negro
            "Solo enfocate en llegar más lejos que ayer", // Blanco
            "...", // Negro
            "Creé en ti mismo, evoluciona", // Blanco
            "¿Podré?", // Negro
            "No dudes, ¡Avanza!", // Blanco
            "¿En verdad podré?", // Negro
            "Llegaras lejos chico, confia", // Blanco
            "Qui-quiero llegar alto", // Negro
            "¡Aspira a la grandeza!", // Blanco
            "Quiero volver alla", // Negro
            "¡Levantate!, ¡Enfrenta tus temores!", // Blanco
            "¡Quiero tener una vida que merezca ser vivida!", // Negro
            "Ahora encara tus miedos... ¡Y vencelos!" // blanco
        ].iter().map(|x| x.to_string()).collect::<Vec<String>>();

    *game
    .dialogos
    .entry("eng".to_string())
    .or_insert_with(Vec::new) = vec![
        "...", // Black
        "Why are you running away?", // White
        "Out there is not my place", // Black
        "Why do you say that?", // White
        "...", // Black
        "Did life get hard?", // White
        "...", // Black
        "...", // White
        "There's nothing I can do", // Black
        "What makes you think that?", // White
        "I don't know where I belong", // Black
        "...", // White
        "I'm empty...", // Black
        "That means you have a canvas to paint", // White
        "I don't understand...", // Black
        "Of course you do. The possibilities are endless", // White
        "What if I fall behind everyone else?", // Black
        "Just focus on going further than yesterday", // White
        "...", // Black
        "Believe in yourself, evolve", // White
        "Will I be able to?", // Black
        "Don't doubt, move forward!", // White
        "Will I really be able to?", // Black
        "You'll go far kid, trust me", // White
        "I-I want to reach high", // Black
        "Aim for greatness!", // White
        "I want to go back out there", // Black
        "Stand up and face your fears!", // White
        "I want to have a life worth living!", // Black
        "Now face your fears... And conquer them!", // White
    ]
    .into_iter()
    .map(|x| x.to_string())
    .collect();

    // Preparación de entidades
    game.camara2d.target = Vec2::ZERO;
    let scene_center = game.camara2d.target;

    // elementos de fondo
    game.world.spawn((
        Position(vec2(-VIRTUAL_WIDTH as f32 / 2.0, -VIRTUAL_HEIGHT as f32 / 2.0)),
        Hitbox(vec2(VIRTUAL_WIDTH as f32, VIRTUAL_HEIGHT as f32)),
        FormaSimple(WHITE)
    ));
    // animables de fondo
    game.world.spawn((
        Position(vec2(-VIRTUAL_WIDTH as f32 * 1.8, -VIRTUAL_HEIGHT as f32 / 2.0)),
        Hitbox(vec2(VIRTUAL_WIDTH as f32, VIRTUAL_HEIGHT as f32)),
        FormaSimple(BLACK),
        EntidadAnimable("Masa oscura".to_string())
    ));
    game.world.spawn((
        Position(vec2(scene_center.x - (VIRTUAL_WIDTH as f32 / 2.0), 200.0)),
        Hitbox(vec2(VIRTUAL_WIDTH as f32, 8.0)),
        FormaSimple(BLACK),
        EntidadAnimable("suelo oscuro".to_string())
    ));
    game.world.spawn((
        Position(vec2(-VIRTUAL_WIDTH as f32 * 1.8, 200.0)),
        Hitbox(vec2(VIRTUAL_WIDTH as f32, 8.0)),
        FormaSimple(WHITE),
        EntidadAnimable("suelo blanco".to_string())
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
        Position(vec2(-200.0 * 7.0, 130.0)),
        game.recursos.player_sheet_white.clone(),
        game.recursos.player_animatedsprite.clone(),
        SpriteData::default(),
        EntidadAnimable("Jugador white".to_string())
    ));
}

pub fn act2_update(game: &mut GameManager) {
    // Variables importantes
    let delta = get_frame_time();
    let mut personajes_en_escena = false;

    // La variante blanca del jugador
    let white_pos = game
        .world
        .query::<(&EntidadAnimable, &Position)>()
        .iter()
        .find_map(|(entidad, pos)| {
            if entidad.0.to_lowercase() == "jugador white".to_string() {
                Some(pos.0)
            } else {
                None
            }
        })
        .unwrap_or_else(|| Vec2::ZERO);

    for (entidad_animable, position, sprite_data, animated_sprite)
    in game.world.query_mut::<(&EntidadAnimable, &mut Position, &mut SpriteData, &mut AnimatedSprite)>() {
        animated_sprite.update();

        if entidad_animable.0.to_lowercase() == "jugador white".to_string() {
            if position.0.x < -200.0 {
                position.0.x += 150.0 * delta;
                animated_sprite.set_animation(1);
            } else {
                animated_sprite.set_animation(0);
                personajes_en_escena = true;
            }
        }

        if entidad_animable.0.to_lowercase() == "jugador black".to_string() {
            if white_pos.x >= -400.0 {
                sprite_data.is_flip = true;
            }
        }
    }


    // Para formas simples
    for (entidad_animable, position)
    in game.world.query_mut::<(&EntidadAnimable, &mut Position)>().with::<&FormaSimple>() {
        if entidad_animable.0.to_lowercase() == "masa oscura" || entidad_animable.0.to_lowercase() == "suelo blanco" {
            if position.0.x < -VIRTUAL_WIDTH as f32 {
                position.0.x += 200.0 * delta;
            }
        }
    }


    // Dialogos
    if !personajes_en_escena { return; }
    // Primero verifica si es mayor a 0 el contador de textos
    let texto_cantidad = game
        .world
        .query::<&TextoDialogo>()
        .iter()
        .count();

    // Solo permitirá avanzar si también todo el texto ya fue renderizado
    let texto_renderizado = game
        .world
        .query::<&TextoDialogo>()
        .iter()
        .any(|x| { x.completamente_renderizado });

    // No avanzará si no está renderizado o si la cantidad es mayor a 0
    if !texto_renderizado && texto_cantidad != 0 { return }

    if is_mouse_button_pressed(MouseButton::Left) {
        let idioma_elegido = game.idioma.clone();
        // Esto hace avanzar los dialogos
        if game.dialogo_counter < game.dialogos.entry(idioma_elegido.clone()).or_default().len() {
            game.dialogo_counter += 1;
        } else {
            game.actos_terminados.1 = true;
            game.scene = Scene::Act3(false);
        }


        let dialogo_actual = game
            .dialogos
            .entry(idioma_elegido.clone())
            .or_default()
            .get(game.dialogo_counter - 1).expect("Acto 2 [Error]: Dialogo no encontrado")
            .to_owned();

         let entities = game
                .world
                .query::<Entity>()
                .with::<&TextoDialogo>()
                .iter()
                .collect::<Vec<Entity>>();

            for entidad_guardada in entities {
                game.world.despawn(entidad_guardada).ok();
            }

        if game.dialogo_counter % 2 == 0 {

            // Personaje claro habla
            sistemas::crear_dialogo(game, dialogo_actual, vec2(-450.0, -20.0), WHITE);
        } else {
            // Personaje oscuro habla
            sistemas::crear_dialogo(game, dialogo_actual, vec2(200.0, -20.0), BLACK);
        }
    }

}

pub fn act2_draw(game: &mut GameManager) {
    clear_background(BLACK); // Si no se pone da problemas al reutilizarlo en la final screen xd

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

    sistemas::sis_render_dialogos(game);

    sistemas::draw_vignette(&game, 0.6, WHITE);
}

pub fn act3_init(game: &mut GameManager) {
    game.camara2d.target = Vec2::ZERO;
    game.actos_terminados = (true, true, false);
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


    let hitbox = vec2(160.0, 90.0);
    let aligned = game.camara2d.target - (hitbox / 2.0);

    let offset_x;

    let mensaje_matar;
    if game.idioma == "eng" {
        mensaje_matar = "Slay Your Demons";
        offset_x = -30.0;
    } else {
        mensaje_matar = "Mata tus demonios";
        offset_x = -30.0;
    }

    sistemas::crear_titulo(game, mensaje_matar, vec2(aligned.x + offset_x, 100.0), WHITE, TextoEscala(25));

}


pub fn act3_update(game: &mut GameManager) {
    sistemas::sis_actualizar(&mut game.world, &game.recursos, &mut game.camara2d, &mut game.scene, &mut game.puntaje_global, &game.idioma, &game.frases_desmotivadoras);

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
            game.recursos.demon_sheet_white.clone(),
            game.recursos.demon_animatedsprite.clone(),
            SpriteData::default(),
            Volar,
            Demonio
        ));
    }

    if game.puntaje_global >= 100 {
        game.scene = Scene::FinalScreen(false);
        game.actos_terminados = (true, true, true);
        game.puntaje_global = 0;
    }
}


pub fn final_screen_init(game: &mut GameManager) {
    game.world.clear();
    game.camara2d.target = Vec2::ZERO;
    
    let hitbox = vec2(160.0, 90.0);
    let aligned = game.camara2d.target - (hitbox / 2.0);

    let final_message;
    let final_title;
    let ultimas_palabras;
    let ultimas_palabras_offset_x;
    let offset_x;
    
    if game.idioma == "eng" {
        final_message = "Thanks for playing";
        final_title = "You made it through. Congratulations!";
        ultimas_palabras = "Fear may hold us back, but choosing to face it is up to us.";
        offset_x = -210.0;
        ultimas_palabras_offset_x = -150.0;
    } else {
        final_message = "Gracias por jugar";
        final_title = "Pasaste tu prueba, ¡Felicidades!";
        ultimas_palabras = "Los miedos nos pueden frenar, pero es nuestra elección el afrontarlos.";
        offset_x = -160.0;
        ultimas_palabras_offset_x = -200.0;
    }

    sistemas::crear_titulo(game, final_title, vec2(aligned.x + offset_x, -200.0), BLACK, TextoEscala(30));

    sistemas::crear_dialogo(game, ultimas_palabras, vec2(aligned.x + ultimas_palabras_offset_x, -90.0), WHITE);
    sistemas::crear_dialogo(game, final_message, vec2(aligned.x, -70.0), WHITE);

    let alignedtwo = vec2(aligned.x, aligned.y + (hitbox.y + 8.0));
    game.world.spawn((
        Position(alignedtwo),
        Hitbox(hitbox),
        FormaSimple(GREEN),
        game.recursos.botones_sheet.clone(),
        game.recursos.botones_animatedsprite.clone(),
        SpriteData { frame_inicial: 2, offset: vec2(-40.0, -80.0), scale: vec2(10.0, 10.0), ..Default::default() }, // 2 es menu
        Boton("menu".to_string())
    ));
}

pub fn final_screen_draw(game: &mut GameManager) {
    clear_background(BLACK);

    sistemas::sis_render_botones(game);
    sistemas::sistema_botones(game);

    sistemas::sis_render_dialogos(game);

    let pos = game.camara2d.target - vec2(VIRTUAL_WIDTH as f32 * 0.5, VIRTUAL_HEIGHT as f32 * 0.5);
    draw_texture_ex(&game.recursos.final_screen_image, pos.x, pos.y - 300.0, WHITE, DrawTextureParams { dest_size: Some(vec2(1300.0, 1300.0)), ..Default::default() });

    sistemas::draw_vignette(&game, 0.1, BLACK);
}
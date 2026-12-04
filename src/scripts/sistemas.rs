use macroquad::{audio::stop_sound, experimental::animation::AnimatedSprite, rand::gen_range};

use crate::*;

const GRAVEDAD: f32 = 800.0;
const SUELO: f32 = 250.0;

pub fn sis_actualizar(
    world: &mut World,
    recursos: &recursos::Recursos,
    camara2d: &mut Camera2D,
    scene: &mut Scene,
    puntuacion_global: &mut i32,
    idioma: &String,
    frases_desmotivadoras: &HashMap<String, Vec<String>>,
) {
    let delta = get_frame_time().min(0.05);
    let mut entidades_borrables: Vec<Entity> = Vec::new(); // Entidades que seran borradas al final de la función

    let jugador_center = world
        .query::<(&Jugador, &Position, &Hitbox)>()
        .iter()
        .map(|(_, pos, hitbox)| vec2(pos.0.x + (hitbox.0.x / 2.0), pos.0.y + (hitbox.0.y / 2.0)))
        .next()
        .unwrap_or_else(|| panic!("No hay ningun Jugador"));

    let mut mouse_pos: Vec2 = mouse_en_mundo(camara2d);
    mouse_pos.y = -mouse_pos.y;

    for (escudo_option, espada_option, position, hitbox, spritedata_option) in
        world.query_mut::<(Option<&Escudo>, Option<&Espada>, &mut Position, &Hitbox, Option<&mut SpriteData>)>()
    {
        // Caso para el ESCUDO
        if let Some(_) = escudo_option {
            let speed = 900.0;
            let max_distance = 150.0;

            let escudo_center = position.0 + (hitbox.0 * 0.5);

            let to_mouse_vec = mouse_pos - escudo_center;
            let dist_to_mouse = to_mouse_vec.length();
            let step = (speed * delta).min(dist_to_mouse);

            let mut new_center = escudo_center + to_mouse_vec.normalize_or_zero() * step;

            let offset_from_player = new_center - jugador_center;
            if offset_from_player.length() > max_distance {
                new_center = jugador_center + offset_from_player.normalize_or_zero() * max_distance;
            }

            position.0 = new_center - (hitbox.0 * 0.5);
        }

        // Caso para la ESPADA
        if espada_option.is_some() {
            let max_distance = 100.0;

            let offset_from_player = mouse_pos - jugador_center;
            let new_center = if offset_from_player.length() > max_distance {
                jugador_center + offset_from_player.normalize_or_zero() * max_distance
            } else {
                mouse_pos
            };

            position.0 = new_center - (hitbox.0 * 0.5);

            // Rotación apuntando desde el jugador hacia el mouse
            let dir = mouse_pos - jugador_center;
            if let Some(sprite_data) = spritedata_option {
                if position.0.x + (hitbox.0.x / 2.0) < jugador_center.x {
                    sprite_data.is_flip = false;
                    sprite_data.is_flip_h = true;
                } else {
                    sprite_data.is_flip = false;
                    sprite_data.is_flip_h = false;
                }
                sprite_data.rotation = dir.y.atan2(dir.x);
            }
        }
    }

    for animated_sprite in world.query_mut::<&mut AnimatedSprite>() {
        animated_sprite.update();
    }

    for (
        position,
        velocity,
        max_speed_option,
        hitbox,
        animated_sprite,
        sprite_data,
        on_floor,
        capacidad_volar,
        jugador_estado_option,
        demonio_option,
    ) in &mut world.query::<(
        &mut Position,
        &mut Velocity,
        Option<&MaxSpeed>,
        &mut Hitbox,
        &mut AnimatedSprite,
        &mut SpriteData,
        &mut OnFloor,
        Option<&Volar>,
        Option<&mut JugadorEstado>,
        Option<&mut Demonio>,
    )>() {

        if position.0.y + hitbox.0.y >= SUELO {
            position.0.y = SUELO - hitbox.0.y;
            velocity.0.y = 0.0;
            on_floor.0 = true;
        } else {
            on_floor.0 = false;
        }

        if let Some(jugador_estado) = jugador_estado_option {
            sis_actualizar_jugador(
                delta,
                position,
                hitbox,
                velocity,
                animated_sprite,
                sprite_data,
                jugador_estado,
                on_floor,
            );
            sis_actualizar_camara(camara2d, delta, position);
        }
        if let Some(_) = demonio_option
            && let Some(max_speed) = max_speed_option
        {
            sis_actualizar_demonios(
                &jugador_center,
                delta,
                position,
                hitbox,
                velocity,
                max_speed,
                animated_sprite,
                sprite_data,
                on_floor,
            );
        }

        if capacidad_volar.is_none() {
            velocity.0.y += GRAVEDAD * delta;
        }
    }

    for (position, velocity) in world.query_mut::<(&mut Position, &mut Velocity)>() {
        position.0.x += velocity.0.x * delta;
        position.0.y += velocity.0.y * delta;
    }

    // Enemigos
    let mut proyectiles_inicial_position = Vec::new();
    for (entidad, _, position, cadencia, delay_time) in world.query_mut::<(
        Entity,
        &Demonio,
        &Position,
        &DisparoCadencia,
        &mut DisparoTimeDelay,
    )>() {
        delay_time.0 -= delta;

        if delay_time.0 <= 0.0 {
            proyectiles_inicial_position.push(position.0);
            delay_time.0 = cadencia.0;
        }
        if position.0.x - jugador_center.x < -800.0 {
            entidades_borrables.push(entidad);
        }
    }

    for pos in proyectiles_inicial_position {
        crear_proyectil_insulto(world, recursos, idioma, frases_desmotivadoras, pos, jugador_center);
    }

    sis_colisiones(world, recursos, delta, &mut entidades_borrables, &scene, puntuacion_global);

    // Limite del puntaje
    if *puntuacion_global > 100 {
        *puntuacion_global = 100;
    }

    for (entidad, position, life_option, lifetime_option) in
        world.query_mut::<(Entity, &Position, Option<&mut Life>, Option<&mut LifeTime>)>()
    {
        let esta_lejos = position.0.x < jugador_center.x - 800.0 || position.0.y > 500.0;

        if let Some(life) = life_option {
            if life.0 <= 0.0 || esta_lejos {
                entidades_borrables.push(entidad);
            }
        }
        if let Some(lifetime) = lifetime_option {
            lifetime.0 -= delta;

            if lifetime.0 <= 0.0 || esta_lejos {
                entidades_borrables.push(entidad);
                play_sound(&recursos.sonido_demon_dead, PlaySoundParams { looped: false, volume: 0.9 });
            }
        }
    }

    if world
        .query::<(&Jugador, &Life)>()
        .iter()
        .map(|(_, life)| life.0)
        .next()
        .expect("Ya no hay jugador")
        <= 0.0
    {
        *scene = Scene::GameOver(false);
        return;
    }

    borrar_entidades(world, entidades_borrables);
}

pub fn sistema_botones(game: &mut GameManager) {
    let mut mouse_pos: Vec2 = mouse_en_mundo(&game.camara2d);
    mouse_pos.y = -mouse_pos.y;

    for (boton, posicion, hitbox) in &mut game.world.query::<(&Boton, &Position, &Hitbox)>() {
        // PLAY GAME

        if !is_mouse_button_pressed(MouseButton::Left) { continue; }
        if !(mouse_pos.x > posicion.0.x && mouse_pos.x < posicion.0.x + hitbox.0.x && mouse_pos.y > posicion.0.y && mouse_pos.y <  posicion.0.y + hitbox.0.y) { continue; }

        let boton_name = boton.0.to_lowercase();
        if boton_name == "play" {
            if game.actos_terminados == (true, true, false) || game.actos_terminados == (true, false, false) {
                game.scene = Scene::Act3(false)
            } else {
                game.scene = Scene::Act1(false)
            }
        }
        if boton_name == "menu" { game.scene = Scene::Menu(false) }
        if boton_name == "quit" { std::process::exit(0) }
        if boton_name == "spanish" { game.idioma = "esp".to_string() }
        if boton_name == "english" { game.idioma = "eng".to_string() }
        if boton_name == "spanish" || boton_name == "english" {
            game.scene = Scene::Menu(false);
        }
        
    }
}

pub fn sis_colisiones(
    world: &mut World,
    recursos: &recursos::Recursos,
    delta: f32,
    entidades_borrables: &mut Vec<Entity>,
    scene: &Scene,
    puntuacion_global: &mut i32,
) {
    let mut quitar_vida_entidad: Vec<(Entity, f32)> = Vec::new();

    for (proyectil_entidad, tipo, position1, hitbox1) in
        &mut world.query::<(Entity, Or<&Proyectil, &DamageToJugador>, &Position, &Hitbox)>().without::<&MasaOscura>()
    {
        for (entidad, jd, pos2, hitbox2, _) in
            &mut world.query::<(Entity, Or<&Jugador, &Demonio>, &Position, &Hitbox, &Life)>()
        {
            if entidades_colisionando(position1.0, hitbox1.0, pos2.0, hitbox2.0) {
                // Despues veré como arreglo este desastre :V
                if jd.left().is_some() && tipo.left().is_some() {
                    if let Some(v) = tipo.right() {
                        quitar_vida_entidad.push((entidad, v.0));
                        entidades_borrables.push(proyectil_entidad);
                        break;
                    }
                }
            }
        }

        for (position2, hitbox2) in &mut world.query::<(&Position, &Hitbox)>().with::<Or<&Escudo, &Espada>>() {
            if entidades_colisionando(position1.0, hitbox1.0, position2.0, hitbox2.0) {
                // Evita borrrar la masa oscura xd
                entidades_borrables.push(proyectil_entidad);
                play_sound(&recursos.sonido_proyectil_explode, PlaySoundParams { looped: false, volume: 0.7 });
                if matches!(scene, Scene::Act1(_)) {
                    *puntuacion_global += 1; // Forma 1 de obtener puntuacion
                    break;
                }
                
            }
        }
    }


    for (enemigo_entidad, enemigo_pos, enemigo_hitbox) in &mut world.query::<(Entity, &Position, &Hitbox)>().with::<&Demonio>() {
        for (espada_pos, espada_hitbox) in &mut world.query::<(&Position, &Hitbox)>().with::<&Espada>() {
            if entidades_colisionando(enemigo_pos.0, enemigo_hitbox.0, espada_pos.0, espada_hitbox.0) {
                quitar_vida_entidad.push((enemigo_entidad, 50.0)); // La vida valio queso, de un golpe se muere xd
                *puntuacion_global += 2; // Forma 2 de obtener puntuacion (no hay más)
                play_sound(&recursos.sonido_ataque_espada, PlaySoundParams { looped: false, volume: 0.9 });
            }
        }
    }

    // Perder vida
    for (entidad_guardada, vida_restar) in quitar_vida_entidad.into_iter() {
        for (entidad_actual, life, _) in
            world.query_mut::<(Entity, &mut Life, Or<&Jugador, &Demonio>)>()
        {
            if entidad_guardada != entidad_actual {
                continue;
            }

            play_sound(&recursos.sonido_proyectil_explode, PlaySoundParams { looped: false, volume: 0.7 });
            life.0 -= vida_restar;
            break;
        }
    }

    // Cuando la masa oscura golpeé al jugador
    let masa_option = world.query::<(&Position, &Hitbox, &DamageToJugador)>().with::<&MasaOscura>().iter().map(|(a, b, c)| { (a.0, b.0, c.0) }).next();
    let jugador_option = world.query::<(&Position, &Hitbox)>().with::<&Jugador>().iter().map(|(a, b)| { (a.0, b.0) }).next();

    if let Some((masa_pos, masa_hitbox, masa_hit)) = masa_option && let Some((jugador_pos, jugador_hitbox)) = jugador_option {
        if entidades_colisionando(masa_pos, masa_hitbox, jugador_pos, jugador_hitbox) {
            for (velocity, life) in world.query_mut::<(&mut Velocity, &mut Life)>().with::<&Jugador>() {
                life.0 -= masa_hit * delta;
                velocity.0.x += 1000.0;
            }
        }
    }
}

fn entidades_colisionando(p1: Vec2, h1: Vec2, p2: Vec2, h2: Vec2) -> bool {
    p1.x + h1.x > p2.x && p1.x < p2.x + h2.x && p1.y + h1.y > p2.y && p1.y < p2.y + h2.y
}

fn borrar_entidades(world: &mut World, entidades_borrables: Vec<Entity>) {
    for entidad in entidades_borrables.into_iter() {
        world.despawn(entidad).ok();
    }
}

fn sis_actualizar_jugador(
    delta: f32,
    position: &mut Position,
    hitbox: &mut Hitbox,
    velocity: &mut Velocity,
    animated_sprite: &mut AnimatedSprite,
    sprite_data: &mut SpriteData,
    jugador_estado: &mut JugadorEstado,
    on_floor: &mut OnFloor,
) {
    let plus_velocity_x = 800.0;
    let max_speed_x = 250.0;
    let friccion = 600.0;
    let jump_force = -400.0;
    let mut dirx: f32 = 0.0;

    if is_key_down(KeyCode::D) {
        dirx = 1.0;
        sprite_data.is_flip = false;
    }
    if is_key_down(KeyCode::A) {
        dirx = -1.0;
        sprite_data.is_flip = true;
    }

    velocity.0.x = clamp(velocity.0.x, -max_speed_x, max_speed_x);

    if (!is_key_down(KeyCode::A) && !is_key_down(KeyCode::D))
        || *jugador_estado == JugadorEstado::Attack
    {
        if velocity.0.x > 0.0 {
            velocity.0.x -= friccion * delta;
            if velocity.0.x < 0.0 {
                velocity.0.x = 0.0
            }
        }
        if velocity.0.x < 0.0 {
            velocity.0.x += friccion * delta;
            if velocity.0.x > 0.0 {
                velocity.0.x = 0.0
            }
        }
    }

    if is_key_pressed(KeyCode::Space) && on_floor.0 {
        velocity.0.y = jump_force;
    }

    if *jugador_estado != JugadorEstado::Attack {
        velocity.0.x += dirx * plus_velocity_x * delta;
    }

    //if is_key_pressed(KeyCode::G) && *jugador_estado != JugadorEstado::Attack {
    //    animated_sprite.set_frame(0);
    //    *jugador_estado = JugadorEstado::Attack;
    //}

    // Control de animaciones y hitbox
    match *jugador_estado {
        JugadorEstado::Idle => {
            animated_sprite.set_animation(0);
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::A) {
                *jugador_estado = JugadorEstado::Run
            }
            if !on_floor.0 {
                animated_sprite.set_frame(0);
                *jugador_estado = JugadorEstado::IdleJump;
            }
        }
        JugadorEstado::Run => {
            animated_sprite.set_animation(1);
            if !is_key_down(KeyCode::D) && !is_key_down(KeyCode::A) {
                *jugador_estado = JugadorEstado::Idle
            }
            if !on_floor.0 && animated_sprite.is_last_frame() {
                animated_sprite.set_frame(0);
                *jugador_estado = JugadorEstado::RunJump;
            }
        }
        JugadorEstado::Attack => { // TODO: En deshuso
            animated_sprite.playing = true;
            animated_sprite.set_animation(4);
            if animated_sprite.is_last_frame() {
                *jugador_estado = JugadorEstado::Idle
            }
        }
        JugadorEstado::IdleJump => {
            animated_sprite.set_animation(2);
            if animated_sprite.is_last_frame() {
                animated_sprite.playing = false;
            }
            if on_floor.0 {
                animated_sprite.playing = true;
                animated_sprite.set_animation(0);
                *jugador_estado = JugadorEstado::Idle
            }
        }
        JugadorEstado::RunJump => {
            animated_sprite.set_animation(3);
            if animated_sprite.is_last_frame() {
                animated_sprite.playing = false;
            }
            if on_floor.0 {
                animated_sprite.playing = true;
                animated_sprite.set_animation(1);
                *jugador_estado = JugadorEstado::Run
            }
        }
    }
}

fn sis_actualizar_demonios(
    jugador_center: &Vec2,
    delta: f32,
    position: &mut Position,
    hitbox: &Hitbox,
    velocity: &mut Velocity,
    max_speed: &MaxSpeed,
    animated_sprite: &mut AnimatedSprite,
    sprite_data: &mut SpriteData,
    on_floor: &mut OnFloor,
) {
    let self_center = vec2(
        position.0.x + (hitbox.0.x * 0.5),
        position.0.y + (hitbox.0.y * 0.5),
    );

    let hacia_jugador = *jugador_center - self_center;
    let distancia = hacia_jugador.length();

    // Dirección al jugador
    let dir_jugador = if distancia > 0.001 {
        hacia_jugador / distancia
    } else {
        Vec2::ZERO
    };

    let dist_minima = 250.0; // Si está más cerca que esto, retrocede suave
    let dist_maxima = 400.0; // Si está más lejos que esto, se acerca
    let velocidad_max = max_speed.0;

    // Elegir la velocidad deseada según la distancia
    let vel_deseada = if distancia > dist_maxima {
        dir_jugador * velocidad_max
    } else if distancia < dist_minima {
        -dir_jugador * (velocidad_max * 0.65)
    } else {
        Vec2::ZERO
    };
    let suavizado = 8.0;
    let factor = 1.0 - (-suavizado * delta).exp();
    velocity.0 = velocity.0.lerp(vel_deseada, factor);

    let limite_y = SUELO - 200.0;
    if position.0.y > limite_y {
        position.0.y = limite_y;
        if velocity.0.y > 0.0 {
            velocity.0.y = 0.0;
        }
    }

    // Control de lo visual
    if jugador_center.x > self_center.x {
        sprite_data.is_flip = false
    } else {
        sprite_data.is_flip = true;
    }
}

fn sis_actualizar_camara(camara2d: &mut Camera2D, delta: f32, objetive_position: &mut Position) {
    let camara_suavizado = 10.0;

    let lerp_factor = 1.0 - (-camara_suavizado * delta).exp();
    camara2d.target.x = camara2d.target.x.lerp(objetive_position.0.x, lerp_factor);
}

pub fn sis_musica(game: &mut GameManager) {
    let play = |m: &macroquad::audio::Sound| {
        stop_sound(&game.recursos.music_tema_principal);
        stop_sound(&game.recursos.music_tema_acto1);
        stop_sound(&game.recursos.music_tema_acto2);
        stop_sound(&game.recursos.music_tema_acto3);
        play_sound(m, PlaySoundParams { volume: 1.0, looped: true } );
    };

    match game.scene {
        Scene::Act1(false) => {
            play(&game.recursos.music_tema_acto1)
        }
        Scene::Act2(false) => {
            play(&game.recursos.music_tema_acto2 );
        }
        Scene::Act3(false) => {
            play(&game.recursos.music_tema_acto3);
        }
        Scene::Menu(false) | Scene::GameOver(false) | Scene::FinalScreen(false) => {
            play(&game.recursos.music_tema_principal);
        },
        _=> {}
    }
}

pub fn sis_render(
    game: &GameManager,
    world: &World,
    recursos: &recursos::Recursos,
    camara2d: &Camera2D,
    puntaje_global_option: Option<&i32>,
) {
    // El acto 2 se dibujará de forma un poco diferente
    if matches!(game.scene, Scene::Act2(_)) { return; }

    let (color_primario, color_secundario);
    if game.scene == Scene::Act1(true) {
        color_primario = WHITE;
        color_secundario = BLACK;
    } else {
        color_primario = BLACK;
        color_secundario = WHITE;
    }

    // FONDO
    clear_background(color_primario);

    for (position, hitbox, texture, animated_sprite_option, sprite_data, invertir_color) in
        &mut world.query::<(
            &Position,
            &Hitbox,
            &Texture2D,
            Option<&AnimatedSprite>,
            &SpriteData,
            Option<&InvertirColor>,
        )>().without::<(&Proyectil, &Boton)>()
    {
        //draw_rectangle(position.0.x, position.0.y, hitbox.0.x, hitbox.0.y, GREEN);

        if let Some(animated_sprite) = animated_sprite_option {
            let rect = animated_sprite.frame().dest_size;
            let tam_dibujo = vec2(rect.x * 5.0, rect.y * 5.0);

            let centro_hitbox = vec2(
                position.0.x + hitbox.0.x * 0.5,
                position.0.y + hitbox.0.y * 0.5,
            );

            let draw_x = centro_hitbox.x - tam_dibujo.x * 0.5;
            let draw_y = centro_hitbox.y - tam_dibujo.y * 0.5;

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
        } else {
            let rect = texture.size();
            let tam_dibujo = vec2(rect.x * 5.0, rect.y * 5.0);

            let centro_hitbox = vec2(
                position.0.x + hitbox.0.x * 0.5,
                position.0.y + hitbox.0.y * 0.5,
            );

            let draw_x = centro_hitbox.x - tam_dibujo.x * 0.5;
            let draw_y = centro_hitbox.y - tam_dibujo.y * 0.5;

            draw_texture_ex(
                &texture,
                draw_x,
                draw_y - 10.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(rect.x * 5.0, rect.y * 5.0)),
                    flip_x: sprite_data.is_flip,
                    flip_y: sprite_data.is_flip_h,
                    rotation: sprite_data.rotation,
                    ..Default::default()
                },
            );
        }

        //let t = format!("Pos xy: {:.2} {:.2}", position.0.x, position.0.y);
        //draw_text(t, position.0.x, position.0.y, 16.0, color_secundario);
    }

    // Formas simples
    for (forma_simple, pos, hit) in &mut world.query::<(&FormaSimple, &Position, &Hitbox)>() {
        //draw_rectangle(pos.0.x, pos.0.y, hit.0.x, hit.0.y, forma_simple.0);
    }

    // Esto renderiza los textos con insultos (proyectiles)
    for (_, position, hitbox, texto) in
        &mut world.query::<(&Proyectil, &Position, &Hitbox, &ProyectilTexto)>()
    {
        draw_rectangle(position.0.x, position.0.y, hitbox.0.x, hitbox.0.y, color_secundario);
        draw_text_ex(
            &texto.0,
            position.0.x,
            position.0.y + 16.0,
            TextParams {
                font: Some(&recursos.fuente_texto),
                font_size: 16,
                color: color_primario,
                ..Default::default()
            },
        );
    }

    // Renderiza las barritas de vida de las entidades
    let barrita_color = Color::new(color_secundario.r, color_secundario.g, color_secundario.b, 0.5);
    for (life, pos) in &mut world.query::<(&Life, &Position)>() {
        let ancho = (life.0 / 100.0) * 70.0;
        draw_rectangle(pos.0.x, pos.0.y - 20.0, ancho, 16.0, barrita_color);
    }

    // Renderizar la puntuación global (Solo para el Acto 1 y 3)
    let is_act1_or_act3 = matches!(game.scene, Scene::Act1(_) | Scene::Act3(_));
    if let Some(puntaje_global) = puntaje_global_option && is_act1_or_act3 {
        // Esta es la barra que hace de suelo xd (la corregí al cambiar como contengo todo el juego)
        draw_rectangle(camara2d.target.x - VIRTUAL_WIDTH as f32, SUELO, 2000.0, 8.0, color_secundario);

        let pos = vec2(
            camara2d.target.x - (VIRTUAL_WIDTH / 2) as f32 + (32.0 * 8.0),
            camara2d.target.y - (VIRTUAL_HEIGHT / 2) as f32,
        );
        draw_rectangle(pos.x - 16.0, pos.y + 16.0, 732.0, 64.0, color_secundario);
        draw_rectangle(
            pos.x - 8.0,
            pos.y + 24.0,
            (*puntaje_global as f32 / 100.0) * 700.0 + 16.0,
            48.0,
            LIGHTGRAY,
        );
        draw_rectangle(
            pos.x,
            pos.y + 32.0,
            (*puntaje_global as f32 / 100.0) * 700.0,
            32.0,
            color_primario,
        );
    }

    draw_vignette(game,0.6, color_secundario);
}

pub fn sis_render_dialogos(game: &mut GameManager) {
    for (texto_dialogo, position, color, texto_escala_option) in game.world.query_mut::<(&mut TextoDialogo, &Position, &Color, Option<&TextoEscala>)>() {
        // Suma y limita el contador para evitar sobrepasar el limite
        texto_dialogo.contador += get_frame_time() * 14.0;
        if texto_dialogo.contador > texto_dialogo.texto.chars().count() as f32 {
            texto_dialogo.contador = texto_dialogo.texto.chars().count() as f32;
            texto_dialogo.completamente_renderizado = true;
        }

        let texto_mostrable = texto_dialogo
            .texto
            .chars()
            .take(texto_dialogo.contador.floor() as usize)
            .collect::<String>();
            
        
        let escala = if let Some(v) = texto_escala_option {
            v.0
        } else {
            16
        };

        draw_text_ex(
            texto_mostrable,
            position.0.x,
            position.0.y + 16.0,
            TextParams {
                font: Some(&game.recursos.fuente_texto),
                font_size: escala,
                color: *color,
                ..Default::default()
            },
        );
    }
}

pub fn sis_render_botones(game: &mut GameManager) {
    for (position, hitbox, sprite_data, texture, animated_sprite) in game.world.query_mut::<(&Position, &Hitbox, &SpriteData, &Texture2D, &mut AnimatedSprite)>().with::<&Boton>() {
        let rect = animated_sprite.frame().dest_size;
        let tam_dibujo = vec2(rect.x * 5.0, rect.y * 5.0);

        let centro_hitbox = vec2(
            position.0.x + hitbox.0.x * 0.5,
            position.0.y + hitbox.0.y * 0.5,
        );

        let draw_x = centro_hitbox.x - tam_dibujo.x * 0.5;
        let draw_y = centro_hitbox.y - tam_dibujo.y * 0.5;

        animated_sprite.set_frame(sprite_data.frame_inicial);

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
}

// Auxiliares
pub fn crear_dialogo<T: AsRef<str>>(game: &mut GameManager, texto: T, pos: Vec2, color: Color) {
    // Asegura que no se vuelva a crear otro texto clonado
    let exist = game
        .world
        .query::<&TextoDialogo>()
        .iter()
        .any(|x| { &x.texto == texto.as_ref() });

    // No avanzará si ya existe
    if exist { return }

    // crea el nuevo texto
    game
        .world
        .spawn((
            Position(pos),
            color,
            TextoDialogo { texto: texto.as_ref().to_owned(), contador: 0.0, completamente_renderizado: false }
        ));
}

pub fn crear_titulo<T: AsRef<str>>(game: &mut GameManager, texto: T, pos: Vec2, color: Color, scale: TextoEscala) {
    // Asegura que no se vuelva a crear otro texto clonado
    let exist = game
        .world
        .query::<&TextoDialogo>()
        .iter()
        .any(|x| { &x.texto == texto.as_ref() });

    // No avanzará si ya existe
    if exist { return }

    // crea el nuevo texto
    game
        .world
        .spawn((
            Position(pos),
            scale,
            color,
            TextoDialogo { texto: texto.as_ref().to_owned(), contador: 0.0, completamente_renderizado: false }
        ));
}

// Por que le puse este nombre xd?
fn crear_proyectil_insulto(
    world: &mut World,
    recursos: &recursos::Recursos,
    idioma: &String,
    frases_desmotivadoras: &HashMap<String, Vec<String>>,
    origen: Vec2,
    direccion: Vec2,
) {
    let direccion = vec2(direccion.x + gen_range(-50.0, 150.0), direccion.y - 100.0);
    let dir = (direccion - origen).normalize_or_zero();
    let velocidad = gen_range(400.0, 500.0);

    let random_number = gen_range(0, frases_desmotivadoras.get(idioma).expect("Crear Proyectil: Algo salio mal (1)").len());
    let frase = frases_desmotivadoras
    .get(idioma)
    .expect("Crear Proyectil: Algo salio mal (2)")
    .get(random_number)
    .expect("Crear Proyectil: La frase no existe (3)")
    .to_owned();

    play_sound(&recursos.sonido_proyectil_disparado, PlaySoundParams { looped: false, volume: 0.9 });
    world.spawn((
        Position(origen),
        Hitbox(vec2(frase.chars().count() as f32 * 9.5, 20.0)),
        Velocity(vec2(dir.x * velocidad, dir.y * velocidad)),
        ProyectilTexto(frase),
        LifeTime(8.0),
        DamageToJugador(25.0),
        Proyectil,
    ));
}
pub fn draw_vignette(game: &GameManager, intensity: f32, color: Color) {
    if intensity <= 0.0 {
        return;
    }
    
    let layers = 100;

    let opacidad_multiplicador: f32 = if color == BLACK { 2.0 } else { 10.0 };
    
    let pos = game.camara2d.target;
    for i in 0..layers {
        let porcentaje = (i as f32 / layers as f32) * (256.0 * 3.0);
        let opacidad = porcentaje * intensity;
        draw_circle_lines(pos.x, pos.y, porcentaje, 9.0, Color::new(color.r, color.g, color.b, opacidad / (255.0 * opacidad_multiplicador)));
    }
}


pub fn inicializar_dialogos_y_frases(game: &mut GameManager) {
    *game.frases_desmotivadoras
        .entry("esp".to_string())
        .or_insert_with(Vec::new) = vec![
            "no puedes",
            "no seras alguien grande",
            "No llegaras lejos",
            "mejor rindete",
            "es inutil intentarlo",
            "solo pierdes el tiempo",
            "nunca lo lograras",
            "no sirves para esto",
            "te quedaras atras",
            "no tienes lo que hace falta",
            "todo saldra mal",
            "es demasiado tarde",
            "nadie cree en ti",
            "solo estas estorbando",
            "no cambiaras nada",
            "vas a fracasar",
            "no es para ti",
            "dejalo ya",
            "no vale la pena",
            "siempre caes igual",
            "no estas listo",
            "te estas enganando",
            "no hay salida",
            "eres insuficiente",
            "se te acaba el tiempo",
            "no vas a poder",
            "mejor no intentes",
            "solo te haces ilusiones",
            "no destacaras jamas",
            "vas directo a caer",
            "no tienes oportunidad",
            "es un sueno hueco",
            "no aguantaras mas",
        ]
    .into_iter()
    .map(|x| x.to_string())
    .collect();

    *game.frases_desmotivadoras
        .entry("eng".to_string())
        .or_insert_with(Vec::new) = vec![
            "you cant",
            "you wont be someone great",
            "you wont go far",
            "just give up",
            "its pointless to try",
            "just wasting your time",
            "youll never make it",
            "youre no good at this",
            "youll fall behind",
            "you dont have what it takes",
            "everything will go wrong",
            "its way too late",
            "nobody believes in you",
            "youre just in the way",
            "you wont change anything",
            "youre going to fail",
            "this isnt for you",
            "drop it already",
            "its not worth it",
            "you always fall the same",
            "youre not ready",
            "youre fooling yourself",
            "theres no way out",
            "youre not enough",
            "time is running out",
            "you wont be able to",
            "better not even try",
            "just getting your hopes up",
            "youll never stand out",
            "heading straight for a fall",
            "you dont stand a chance",
            "its an empty dream",
            "you wont last much longer",
        ]
    .into_iter()
    .map(|x| x.to_string())
    .collect();

}


fn mouse_en_mundo(camara2d: &Camera2D) -> Vec2 {
    let (mx, my) = mouse_position();
    let scale = (screen_width() / VIRTUAL_WIDTH as f32).min(screen_height() / VIRTUAL_HEIGHT as f32);
    let dest_w = VIRTUAL_WIDTH as f32 * scale;
    let dest_h = VIRTUAL_HEIGHT as f32 * scale;
    let offset_x = (screen_width() - dest_w) * 0.5;
    let offset_y = (screen_height() - dest_h) * 0.5;

    let virt_x = ((mx - offset_x) / scale).clamp(0.0, VIRTUAL_WIDTH as f32);
    let virt_y = ((my - offset_y) / scale).clamp(0.0, VIRTUAL_HEIGHT as f32);

    // Convierte de coordenadas de pantalla virtual (0..1280, 0..720) a mundo centrado en cámara
    let world_x = (virt_x - VIRTUAL_WIDTH as f32 * 0.5) + camara2d.target.x;
    let world_y = -((virt_y - VIRTUAL_HEIGHT as f32 * 0.5) + camara2d.target.y);

    vec2(world_x, world_y)
}
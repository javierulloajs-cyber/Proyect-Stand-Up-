use macroquad::{experimental::animation::AnimatedSprite, rand::gen_range};

use crate::*;

const GRAVEDAD: f32 = 800.0;
const SUELO: f32 = 250.0;

pub fn sis_actualizar(world: &mut World, recursos: &recursos::Recursos, camara2d: &mut Camera2D, scene: &mut Scene) {
    let delta = get_frame_time().min(0.05);
    let mut entidades_borrables: Vec<Entity> = Vec::new(); // Entidades que seran borradas al final de la función

    let jugador_center = world
        .query::<(&Jugador, &Position, &Hitbox)>()
        .iter()
        .map(|(_, pos, hitbox)| {
            vec2(
                pos.0.x + (hitbox.0.x / 2.0),
                pos.0.y + (hitbox.0.y / 2.0)
            )
        })
        .next().unwrap_or_else(|| { panic!("No hay ningun Jugador") });


    let speed = 900.0;
    let max_distance = 150.0;

    let mut mouse_pos: Vec2 = camara2d.screen_to_world(mouse_position().into());
    mouse_pos.y = -mouse_pos.y;

    for (escudo_option, position, hitbox) in world.query_mut::<(Option<&mut Escudo>, &mut Position, &Hitbox)>() {
        if let Some(_) = escudo_option {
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
    }

    for (
        position, velocity,
        max_speed_option,
        hitbox,
        animated_sprite,sprite_data,
        on_floor, capacidad_volar,
        jugador_estado_option, demonio_option) in &mut world.query::<(
            &mut Position, &mut Velocity,
            Option<&MaxSpeed>,
            &mut Hitbox,
            &mut AnimatedSprite, &mut SpriteData,
            &mut OnFloor, Option<&Volar>,
            Option<&mut JugadorEstado>,
            Option<&mut Demonio>
        )>() {

        animated_sprite.update();

        if position.0.y + hitbox.0.y >= SUELO {
            position.0.y = SUELO - hitbox.0.y;
            velocity.0.y = 0.0;
            on_floor.0 = true;
        } else {
            on_floor.0 = false;
        }

        if let Some(jugador_estado) = jugador_estado_option {
            sis_actualizar_jugador(delta, position, hitbox, velocity, animated_sprite, sprite_data, jugador_estado, on_floor);
            sis_actualizar_camara(camara2d, delta, position);
        }
        if let Some(_) = demonio_option && let Some(max_speed) = max_speed_option  {
            sis_actualizar_demonios(&jugador_center, delta, position, hitbox, velocity, max_speed, animated_sprite, sprite_data, on_floor);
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
    for (entidad, _, position, cadencia, delay_time) in world.query_mut::<(Entity, &Demonio, &Position, &DisparoCadencia, &mut DisparoTimeDelay)>() {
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
        crear_proyectil_insulto(world, recursos, pos, jugador_center);
    }

    // Proyectiles
    
    println!("proyectiles: {}", world.query::<&Proyectil>().iter().count());
    println!("enemigos: {}", world.query::<&Demonio>().iter().count());
    
    sis_colisiones(world, &mut entidades_borrables);

    for (entidad, position, life_option, lifetime_option) in world.query_mut::<(Entity, &Position, Option<&mut Life>, Option<&mut LifeTime>)>() {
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
            }
        }
    }

    if world.query::<(&Jugador, &Life)>().iter().map(|(_, life)| { life.0}).next().expect("Ya no hay jugador") <= 0.0 {
        *scene = Scene::GameOver(false);
        return;
    }

    borrar_entidades(world, entidades_borrables);
}


pub fn sis_colisiones(world: &mut World, entidades_borrables: &mut Vec<Entity>) {
    let mut quitar_vida_entidad = Vec::new();

    for (proyectil_entidad, _, position1, hitbox1) in &mut world.query::<(Entity, &Proyectil, &Position, &Hitbox)>() {
        for (entidad, jd, pos2, hitbox2, _) in &mut world.query::<(Entity, Or<&Jugador, &Demonio>, &Position, &Hitbox, &Life)>() {
            if entidades_colisionando(position1.0, hitbox1.0, pos2.0, hitbox2.0) {
                if jd.left().is_some() {
                    quitar_vida_entidad.push(entidad);
                }
            }
        }

        for (_, position2, hitbox2) in &mut world.query::<(&Escudo, &Position, &Hitbox)>() {
            if entidades_colisionando(position1.0, hitbox1.0, position2.0, hitbox2.0) {
                entidades_borrables.push(proyectil_entidad);
                break;
            }
        }
    }

    for entidad_guardada in quitar_vida_entidad.into_iter() {
        for (entidad_actual, life, jd) in world.query_mut::<(Entity, &mut Life, Or<&Jugador, &Demonio>)>() {
            if entidad_guardada != entidad_actual { continue; }

            if jd.left().is_some() {
                life.0 -= 25.0;
            }
            if jd.right().is_some() {
                life.0 -= 30.0;
            }
        }
    }
}

fn entidades_colisionando(p1: Vec2, h1: Vec2, p2: Vec2, h2: Vec2) -> bool {
    p1.x + h1.x > p2.x && p1.x < p2.x + h2.x &&
    p1.y + h1.y > p2.y && p1.y < p2.y + h2.y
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
    on_floor: &mut OnFloor
)
{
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

    if (!is_key_down(KeyCode::A) && !is_key_down(KeyCode::D)) || *jugador_estado == JugadorEstado::Attack {
        if velocity.0.x > 0.0  {
            velocity.0.x -= friccion * delta;
            if velocity.0.x < 0.0 { velocity.0.x = 0.0 }
        }
        if velocity.0.x < 0.0  {
            velocity.0.x += friccion * delta;
            if velocity.0.x > 0.0 { velocity.0.x = 0.0 }
        }
    }

    if is_key_pressed(KeyCode::Space) && on_floor.0 {
        velocity.0.y = jump_force;
    }

    if *jugador_estado != JugadorEstado::Attack {
        velocity.0.x += dirx * plus_velocity_x * delta;
    }

    if is_key_pressed(KeyCode::G) && *jugador_estado != JugadorEstado::Attack {
        animated_sprite.set_frame(0);
        *jugador_estado = JugadorEstado::Attack;
    }

    // Control de animaciones y hitbox
    match *jugador_estado {
        JugadorEstado::Idle => {
            animated_sprite.set_animation(0);
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::A) { *jugador_estado = JugadorEstado::Run }
            if !on_floor.0 {
                animated_sprite.set_frame(0);
                *jugador_estado = JugadorEstado::IdleJump;
            }
        },
        JugadorEstado::Run => {
            animated_sprite.set_animation(1);
            if !is_key_down(KeyCode::D) && !is_key_down(KeyCode::A) { *jugador_estado = JugadorEstado::Idle }
            if !on_floor.0 && animated_sprite.is_last_frame() {
                animated_sprite.set_frame(0);
                *jugador_estado = JugadorEstado::RunJump;
            }
        },
        JugadorEstado::Attack => {
            animated_sprite.playing = true;
            animated_sprite.set_animation(4);
            if animated_sprite.is_last_frame() { *jugador_estado = JugadorEstado::Idle }
        },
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
        },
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
    on_floor: &mut OnFloor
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

fn sis_actualizar_camara(
    camara2d: &mut Camera2D,
    delta: f32,
    objetive_position: &mut Position
) {
    let camara_suavizado = 10.0;

    let lerp_factor = 1.0 - (-camara_suavizado * delta).exp();
    camara2d.target.x = camara2d.target.x.lerp(objetive_position.0.x, lerp_factor);
}

pub fn sis_render(world: &World, recursos: &recursos::Recursos) {
    for (position, hitbox,
        texture, animated_sprite_option,
        sprite_data, invertir_color
    ) in &mut world.query::<(
            &Position,
            Without<&Hitbox, &Proyectil>, 
            &Texture2D, Option<&AnimatedSprite>, 
            &SpriteData, Option<&InvertirColor>,
        )>() {
        draw_rectangle(position.0.x, position.0.y, hitbox.0.x, hitbox.0.y, GREEN);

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
                draw_x, 
                draw_y - 10.0, 
                WHITE,
                DrawTextureParams {
                    source: Some(animated_sprite.frame().source_rect),
                    dest_size: Some(vec2(rect.x * 5.0, rect.y * 5.0)),
                    flip_x: sprite_data.is_flip,
                    ..Default::default() 
                }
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
                    ..Default::default() 
                }
            );
        }

        let t = format!("Pos xy: {:.2} {:.2}", position.0.x, position.0.y); 
        draw_text(t, position.0.x, position.0.y, 16.0, BLACK);
    }

    // Formas simples
    for (_, pos, hit) in &mut world.query::<(&FormaSimple, &Position, &Hitbox)>() {
        draw_rectangle(pos.0.x, pos.0.y, hit.0.x, hit.0.y, GREEN);
    }

    for (_, position, hitbox, texto) in &mut world.query::<(&Proyectil, &Position, &Hitbox, &ProyectilTexto)>() {
        draw_rectangle(position.0.x, position.0.y, hitbox.0.x, hitbox.0.y, BLACK);
        draw_text_ex(&texto.0, position.0.x, position.0.y + 16.0, TextParams { font: Some(&recursos.fuente_texto), font_size: 16, color: WHITE, ..Default::default() });
    }
}


// Auxiliares
fn crear_proyectil_insulto(world: &mut World, recursos: &recursos::Recursos, origen: Vec2, direccion: Vec2) {
    let dir = (direccion - origen).normalize_or_zero();
    let velocidad = gen_range(350.0, 500.0);

    let insultos = ["no puedes", "no seras alguien grande", "No llegaras lejos"].into_iter().collect::<Vec<&str>>();

    let insulto = insultos.get(gen_range(0, insultos.len())).unwrap().to_string();
    world.spawn((
        Position(origen),
        Hitbox(vec2(insulto.chars().count() as f32 * 9.5, 20.0)),
        Velocity(vec2(dir.x * velocidad, (dir.y * velocidad) + gen_range(-50.0, 50.0))),
        ProyectilTexto(insulto),
        LifeTime(8.0),
        Proyectil
    ));
}
use macroquad::{prelude::*, rand::gen_range};
use hecs::*;

#[path ="scripts/componentes.rs"]
mod componentes;
use componentes::*;
#[path ="scripts/sistemas.rs"]
mod sistemas;
#[path = "scripts/recursos.rs"]
mod recursos;
#[path = "scripts/gameover_screen.rs"]
mod gameover_screen;

const VIRTUAL_WIDTH: i32 = 1280;
const VIRTUAL_HEIGHT: i32 = 720;

#[derive(Debug, PartialEq, Eq)]
enum Scene {
    Menu(bool),
    Act1(bool),
    Act2(bool),
    Act3(bool),
    GameOver(bool),
    FinalScreen(bool)
}

fn config() -> Conf {
    Conf {
        window_title: "Stand Up!".to_string(),
        window_width: VIRTUAL_WIDTH,
        window_height: VIRTUAL_HEIGHT,
        high_dpi: false,
        fullscreen: false,
        sample_count: 1,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(config)]
async fn main() {
    let render_tar = render_target(VIRTUAL_WIDTH as u32, VIRTUAL_HEIGHT as u32);
    render_tar.texture.set_filter(FilterMode::Nearest);
    
    let mut camara2d = Camera2D {
        render_target: Some(render_tar.clone()),
        zoom: vec2(2.0 / VIRTUAL_WIDTH as f32, 2.0 / VIRTUAL_HEIGHT as f32),
        target: vec2(0.0, 0.0),
        ..Default::default()
    };

    let mut world = World::new();
    let recursos = recursos::Recursos::new().await;
    let mut scene = Scene::Act1(false);

    loop {
        // Actualizar
        match scene {
            Scene::Act1(_) => {
                if scene == Scene::Act1(false) {
                    iniciar_acto1(&mut world, &recursos);
                    scene = Scene::Act1(true);
                }

                actualizar_acto1(&mut world, &recursos, &mut camara2d, &mut scene);
            },
            Scene::GameOver(_) => {
                if scene == Scene::GameOver(false) {
                    gameover_screen::gameover_init(&mut world, &recursos, &mut camara2d);
                    scene = Scene::GameOver(true);
                }
            }
            _=> break
        }

        set_camera(&camara2d);
        clear_background(WHITE);
        // Dibujar

        sistemas::sis_render(&world, &recursos);

        draw_rectangle(-50.0, -50.0, 100.0, 100.0, LIME);
        draw_text("Hola mundo", -25.0, -25.0, 16.0, BLACK);

        set_default_camera();

        // Lienzo donde se dibujará todo el juego
        let scale = (screen_width() / VIRTUAL_WIDTH as f32).min(screen_height() / VIRTUAL_HEIGHT as f32);
        let dest_x = VIRTUAL_WIDTH as f32 * scale;
        let dest_y = VIRTUAL_HEIGHT as f32 * scale;
        let x = (screen_width() - dest_x) / 2.0;
        let y = (screen_height() - dest_y) / 2.0;

        draw_texture_ex(&render_tar.texture, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(dest_x, dest_y)), flip_y: false, ..Default::default() });

        next_frame().await;
    }
}


fn iniciar_acto1(world: &mut World, recursos: &recursos::Recursos) {
    world.spawn((
        Position(vec2(0.0, 50.0)),
        Hitbox(vec2(70.0, 130.0)),
        Velocity(Vec2::ZERO),
        OnFloor(false),
        InvertirColor(false),
        Life(100.0),
        recursos.player_sheet_black.clone(),
        recursos.player_animatedsprite.clone(),
        SpriteData::default(),
        JugadorEstado::Idle,
        Jugador
    ));

    world.spawn((
        Position(vec2(0.0, 80.0)),
        Hitbox(vec2(70.0, 80.0)),
        OnFloor(false),
        recursos.shield_sprite.clone(),
        SpriteData::default(),
        Volar,
        Escudo
    ));

    // Objeto que seguira y hara daño al jugador
    world.spawn((
        Position(vec2(-10900.0, 80.0)),
        Hitbox(vec2(10000.0, 400.0)),
        Velocity(vec2(200.0, 0.0)),
        recursos.shield_sprite.clone(),
        SpriteData::default(),
        Volar,
        DamageToJugador(10.0)
    ));
}

fn actualizar_acto1(world: &mut World, recursos: &recursos::Recursos, camara2d: &mut Camera2D, scene: &mut Scene) {
    sistemas::sis_actualizar(world, recursos, camara2d, scene);

    let jugador_pos = world.query::<(&Jugador, &Position)>().into_iter().map(|(_, pos)| { *pos }).next().expect("Sin jugador");

    let insuficientes_demonios  = world.query::<&Demonio>().iter().count() < 10;
    if insuficientes_demonios {
        world.spawn((
            Position(vec2(jugador_pos.0.x + gen_range(900.0, 2500.0), -600.0)),
            MaxSpeed(gen_range(80.0, 150.0)),
            Hitbox(vec2(70.0, 140.0)),
            Velocity(Vec2::ZERO),
            OnFloor(false),
            InvertirColor(false),
            DisparoCadencia(gen_range(3.5, 5.0)),
            DisparoTimeDelay(gen_range(3.0, 5.0)),
            Life(100.0),
            recursos.player_sheet_black.clone(),
            recursos.player_animatedsprite.clone(),
            SpriteData::default(),
            Volar,
            Demonio
        ));
    }
}
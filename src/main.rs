use macroquad::{prelude::*, rand::gen_range};
use hecs::*;

#[path ="scripts/componentes.rs"]
mod componentes;
use componentes::*;
#[path ="scripts/sistemas.rs"]
mod sistemas;
#[path = "scripts/recursos.rs"]
mod recursos;
#[path = "scripts/screens.rs"]
mod screens;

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

struct GameManager {
    camara2d: Camera2D,
    world: World,
    recursos: recursos::Recursos,
    scene: Scene,
    puntaje_global: i32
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
    
    let camara2d = Camera2D {
        render_target: Some(render_tar.clone()),
        zoom: vec2(2.0 / VIRTUAL_WIDTH as f32, 2.0 / VIRTUAL_HEIGHT as f32),
        target: vec2(0.0, 0.0),
        ..Default::default()
    };

    let world = World::new();
    let recursos = recursos::Recursos::new().await;
    let scene = Scene::Act2(false);
    let puntaje_global = 0;

    let mut game = GameManager {
        camara2d,
        world,
        recursos,
        scene,
        puntaje_global
    };

    loop {
        // Actualizar
        match game.scene {
            Scene::Menu(_) =>  {
                if game.scene == Scene::Menu(false) {
                    screens::menu_init(&mut game);
                    game.scene = Scene::Menu(true);
                }

                screens::menu_update(&mut game);
            }
            Scene::Act1(_) => {
                if game.scene == Scene::Act1(false) {
                    iniciar_acto1(&mut game.world, &game.recursos);
                    game.scene = Scene::Act1(true);
                }

                actualizar_acto1(&mut game);
            },
            Scene::Act2(_) => {
                if game.scene == Scene::Act2(false) {
                    screens::act2_init(&mut game);
                    game.scene = Scene::Act2(true);
                }

                screens::act2_update(&mut game);
            },
            Scene::Act3(_) => {
                if game.scene == Scene::Act3(false) {
                    screens::act3_init(&mut game);
                    game.scene = Scene::Act3(true);
                }

                screens::act3_update(&mut game);
            }
            Scene::GameOver(_) => {
                if game.scene == Scene::GameOver(false) {
                    screens::gameover_init(&mut game);
                    game.scene = Scene::GameOver(true);
                }
                screens::gameover_update(&game.world, &mut game.camara2d, &mut game.scene);
            }
            _=> break
        }

        set_camera(&game.camara2d);

        // Dibujar
        // Esceptua solo el acto 2
        match game.scene {
            Scene::Act2(_) => {
                screens::act2_draw(&game);
            },
            _=> {
                sistemas::sis_render(&game, &game.world, &game.recursos, &game.camara2d, Some(&game.puntaje_global));
            }
        }

        // draw_text(format!("{:?}", game.scene), 0.0, 0.0, 16.0, BLACK); // saber la escena actual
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
    world.clear(); // Limpiar antes de comenzar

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

    // Objeto que seguira y hara daño al jugador (Masa oscura)
    world.spawn((
        Position(vec2(-10900.0, 80.0)),
        Hitbox(vec2(10000.0, 400.0)),
        Velocity(vec2(200.0, 0.0)),
        recursos.masa_oscura_sheet.clone(),
        recursos.masa_oscura_animatedsprite.clone(),
        SpriteData {offset: vec2(3700.0, -100.0), scale: vec2(8.0, 8.0), ..Default::default()},
        Volar,
        MasaOscura,
        DamageToJugador(100.0)
    ));
}

fn actualizar_acto1(game: &mut GameManager) {
    sistemas::sis_actualizar(&mut game.world, &game.recursos, &mut game.camara2d, &mut game.scene, &mut game.puntaje_global);

    let jugador_pos = game.world.query::<(&Jugador, &Position)>().into_iter().map(|(_, pos)| { *pos }).next().expect("Sin jugador");

    // Cuenta los demonios
    let insuficientes_demonios  = game.world.query::<&Demonio>().iter().count() < 10;
    // Crea otro hasta que sea igual a 10
    if insuficientes_demonios {
        game.world.spawn((
            Position(vec2(jugador_pos.0.x + gen_range(900.0, 2500.0), -600.0)),
            MaxSpeed(gen_range(80.0, 150.0)),
            Hitbox(vec2(70.0, 140.0)),
            Velocity(Vec2::ZERO),
            OnFloor(false),
            InvertirColor(false),
            DisparoCadencia(gen_range(3.5, 5.0)),
            DisparoTimeDelay(gen_range(3.0, 5.0)),
            Life(100.0),
            game.recursos.player_sheet_black.clone(),
            game.recursos.player_animatedsprite.clone(),
            SpriteData::default(),
            Volar,
            Demonio
        ));
    }

    if game.puntaje_global >= 100 {
        game.scene = Scene::Act2(false);
        game.puntaje_global = 0;
    }
}
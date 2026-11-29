use macroquad::prelude::*;
use hecs::*;

#[path ="scripts/componentes.rs"]
mod componentes;
use componentes::*;
#[path ="scripts/sistemas.rs"]
mod sistemas;
#[path = "scripts/recursos.rs"]
mod recursos;

const VIRTUAL_WIDTH: i32 = 1280;
const VIRTUAL_HEIGHT: i32 = 720;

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

    world.spawn((
        Position(vec2(0.0, 50.0)),
        Hitbox(vec2(70.0, 130.0)),
        Velocity(Vec2::ZERO),
        OnFloor(false),
        InvertirColor(false),
        recursos.player_sheet.clone(),
        recursos.player_animatedsprite.clone(),
        SpriteData::default(),
        JugadorEstado::Idle,
        Jugador
    ));

    world.spawn((
        Position(vec2(0.0, 50.0)),
        Hitbox(vec2(70.0, 130.0)),
        Velocity(Vec2::ZERO),
        OnFloor(false),
        recursos.player_sheet.clone(),
        recursos.player_animatedsprite.clone(),
        SpriteData::default(),
        Volar,
        Escudo
    ));

    world.spawn((
        Position(vec2(100.0, -200.0)),
        Hitbox(vec2(70.0, 140.0)),
        Velocity(Vec2::ZERO),
        OnFloor(false),
        InvertirColor(false),
        DisparoCadencia(2.0),
        DisparoTimeDelay(2.0),
        recursos.player_sheet.clone(),
        recursos.player_animatedsprite.clone(),
        SpriteData { is_flip: true },
        Volar,
        Demonio
    ));

    loop {
        // Actualizar
        sistemas::sis_actualizar(&mut world, &recursos, &mut camara2d);

        set_camera(&camara2d);
        clear_background(LIGHTGRAY);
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
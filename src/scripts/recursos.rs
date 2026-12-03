use futures::future::join_all;
use macroquad::audio::{Sound, load_sound};
use macroquad::experimental::animation::{self, AnimatedSprite, Animation};

use crate::*;

pub struct Recursos {
    pub player_sheet_white: Texture2D,
    pub player_sheet_black: Texture2D,
    pub player_animatedsprite: animation::AnimatedSprite,

    pub shield_sprite: Texture2D,
    pub sword_sprite: Texture2D,

    pub masa_oscura_sheet: Texture2D,
    pub masa_oscura_animatedsprite: animation::AnimatedSprite,

    pub fuente_texto: Font
}

impl Recursos {
    pub async fn new() -> Self {
        let mut rutas_sprites = Vec::new();
        rutas_sprites.push("assets/sprites/Player_Sheet_White.png"); // 0
        rutas_sprites.push("assets/sprites/Player_Sheet_Black.png"); // 1
        rutas_sprites.push("assets/sprites/shield_black.png"); // 2
        rutas_sprites.push("assets/sprites/sword_white.png"); // 3
        rutas_sprites.push("assets/sprites/masa_oscura.png"); // 3

        let sprites_cargados = Self::cargar_texturas(rutas_sprites).await;

        Self {
            player_sheet_white: sprites_cargados[0].clone(),
            player_sheet_black: sprites_cargados[1].clone(),
            player_animatedsprite: AnimatedSprite::new(
                32, 32,
                &[
                    Animation {
                        name: "idle".to_string(),
                        row: 0,
                        frames: 6,
                        fps: 12
                    },
                    Animation {
                        name: "run".to_string(),
                        row: 1,
                        frames: 4,
                        fps: 12
                    },
                    Animation {
                        name: "idle_jump".to_string(),
                        row: 2,
                        frames: 2,
                        fps: 3
                    },
                    Animation {
                        name: "run_jump".to_string(),
                        row: 3,
                        frames: 2,
                        fps: 3
                    },
                    Animation {
                        name: "attack".to_string(),
                        row: 4,
                        frames: 3,
                        fps: 6
                    }
                ],
                true // Loop
            ),

            shield_sprite: sprites_cargados[2].clone(),
            sword_sprite: sprites_cargados[3].clone(),

            masa_oscura_sheet: sprites_cargados[4].clone(),
            masa_oscura_animatedsprite: AnimatedSprite::new(256, 64, &[
                Animation {
                    name: "unic_animation".to_string(),
                    row: 0,
                    frames: 6,
                    fps: 12
                }
            ], true),

            fuente_texto: load_ttf_font("assets/fuentes/Matcha Style.ttf").await.unwrap()
        }
    }
    pub async fn cargar_texturas(rutas: Vec<&str>) -> Vec<Texture2D> {
        let imgs = rutas.iter()
        .map(|x| { load_image(x) });

        let resultados = join_all(imgs).await;

        resultados
            .iter()
            .map(|x| {
                if let Ok(y) = x {
                    let t = Texture2D::from_image(y);
                    t.set_filter(FilterMode::Nearest);
                    t
                }
                else { panic!("Error al intentar cargar la imagen") }
            })
            .collect()
    }
    pub async fn cargar_audios(rutas: Vec<&str>) -> Vec<Sound> {
        let sonidos = rutas.iter()
        .map(|x| { load_sound(x) });

        let resultados = join_all(sonidos).await;

        resultados
            .into_iter()
            .map(|x| {
                x.unwrap_or_else(|e| { panic!("No se pudo importar el sonido: {}", e) })
            })
            .collect()
    }
}
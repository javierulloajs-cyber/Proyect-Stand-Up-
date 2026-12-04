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

    pub demon_sheet_white: Texture2D,
    pub demon_sheet_black: Texture2D,
    pub demon_animatedsprite: animation::AnimatedSprite,

    pub botones_sheet: Texture2D,
    pub botones_animatedsprite: AnimatedSprite,

    pub final_screen_image: Texture2D,

    pub fuente_texto: Font,

    pub music_tema_principal: Sound,
    pub music_tema_acto1: Sound,
    pub music_tema_acto2: Sound,
    pub music_tema_acto3: Sound,

    pub sonido_ataque_espada: Sound,
    pub sonido_demon_dead: Sound,
    pub sonido_proyectil_disparado: Sound,
    pub sonido_proyectil_explode: Sound,
}

impl Recursos {
    pub async fn new() -> Self {
        let mut rutas_sprites = Vec::new();
        rutas_sprites.push("assets/sprites/Player_Sheet_White.png"); // 0
        rutas_sprites.push("assets/sprites/Player_Sheet_Black.png"); // 1

        rutas_sprites.push("assets/sprites/shield_black.png"); // 2
        rutas_sprites.push("assets/sprites/sword_white.png"); // 3

        rutas_sprites.push("assets/sprites/masa_oscura.png"); // 4

        rutas_sprites.push("assets/sprites/demonio_sheet_white.png"); // 5
        rutas_sprites.push("assets/sprites/demonio_sheet_black.png"); // 6

        rutas_sprites.push("assets/sprites/botones_sheet.png"); // 7
        rutas_sprites.push("assets/sprites/final_screen.png"); // 8


        let mut rutas_musica = Vec::new();
        rutas_musica.push("assets/music/TemaPrincipal.wav"); // 0
        rutas_musica.push("assets/music/TemaActo1.wav"); // 1
        rutas_musica.push("assets/music/TemaActo2.wav"); // 2
        rutas_musica.push("assets/music/TemaActo3.wav"); // 3

        let mut rutas_sonidos = Vec::new();
        rutas_sonidos.push("assets/sounds/AttackSword.wav"); // 0
        rutas_sonidos.push("assets/sounds/DemonDead.wav"); // 1
        rutas_sonidos.push("assets/sounds/ProyectilDisparado.wav"); // 2
        rutas_sonidos.push("assets/sounds/Proyectilexplode.wav"); // 3

        let sprites_cargados = Self::cargar_texturas(rutas_sprites).await;

        let musica_cargada = Self::cargar_audios(rutas_musica).await;

        let sonidos_cargados = Self::cargar_audios(rutas_sonidos).await;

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

            demon_sheet_white: sprites_cargados[5].clone(),
            demon_sheet_black: sprites_cargados[6].clone(),
            demon_animatedsprite: AnimatedSprite::new(
                32, 32,
                &[
                    Animation {
                        name: "demon_unic".to_string(),
                        row: 0,
                        frames: 5,
                        fps: 12
                    }
                ],
                true
            ),

            botones_sheet: sprites_cargados[7].clone(),
            botones_animatedsprite: AnimatedSprite::new(
                16, 9,
                &[
                    Animation {
                        name: "botones".to_string(),
                        row: 0,
                        frames: 6,
                        fps: 0
                    }
                ],
                false
            ),

            final_screen_image: sprites_cargados[8].clone(),

            fuente_texto: load_ttf_font("assets/fuentes/Matcha Style.ttf").await.unwrap(),

            music_tema_principal: musica_cargada[0].clone(),
            music_tema_acto1: musica_cargada[1].clone(),
            music_tema_acto2: musica_cargada[2].clone(),
            music_tema_acto3: musica_cargada[3].clone(),

            sonido_ataque_espada: sonidos_cargados[0].clone(),
            sonido_demon_dead: sonidos_cargados[1].clone(),
            sonido_proyectil_disparado: sonidos_cargados[2].clone(),
            sonido_proyectil_explode: sonidos_cargados[3].clone()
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
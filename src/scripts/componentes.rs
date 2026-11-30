use macroquad::prelude::*;

pub struct Position(pub Vec2);
pub struct Hitbox(pub Vec2);
pub struct Velocity(pub Vec2);
pub struct OnFloor(pub bool);
pub struct InvertirColor(pub bool);
pub struct Volar;
pub struct Proyectil;
pub struct ProyectilTexto(pub String);
pub struct DisparoCadencia(pub f32);
pub struct DisparoTimeDelay(pub f32);
pub struct GoToPlayer;
// Componentes complejos con implementación
pub struct SpriteData {
    pub is_flip: bool
}
impl Default for SpriteData {
    fn default() -> Self {
        Self { is_flip: false }
    }
}

// Tags Importantes
pub struct Jugador;
pub struct Escudo;
pub struct Demonio;


// Para maquinas de estado
#[derive(Debug, PartialEq, Eq)]
pub enum JugadorEstado {
    Idle,
    Run,
    IdleJump,
    RunJump,
    Attack
}
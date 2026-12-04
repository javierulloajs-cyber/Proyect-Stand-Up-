use macroquad::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct Position(pub Vec2);
pub struct Hitbox(pub Vec2);
pub struct Velocity(pub Vec2);
pub struct MaxSpeed(pub f32); // Determinar la velocidad maxima de objetos (escudo)
pub struct OnFloor(pub bool); // Este no lo uso creo xd
pub struct InvertirColor(pub bool); // A este momento no lo he usado mucho xd
pub struct Volar; // Esta tampoco lo he usado mucho xd
pub struct Proyectil; 
pub struct ProyectilTexto(pub String); // Lo que contendra cada proyectil
pub struct DisparoCadencia(pub f32); // El tiempo que tardara en dar el siguiente disparo (enemigos)
pub struct DisparoTimeDelay(pub f32); // El tiempo transcurrido antes del siguiente disparo (enemigos)
pub struct DamageToJugador(pub f32); // Es para todos los objetos que le haran daño al jugador
pub struct LifeTime(pub f32); // Para objetos como proyectiles
pub struct Life(pub f32); // Para objetos como el jugador o los enemigos
// Componentes complejos con implementación
pub struct SpriteData { // información importante para su posterior renderizado
    pub is_flip: bool,
    pub is_flip_h: bool,
    pub offset: Vec2,
    pub scale: Vec2,
    pub rotation: f32,
    pub frame_inicial: u32
}
impl Default for SpriteData {
    fn default() -> Self {
        Self {
            is_flip: false,
            is_flip_h: false,
            offset: vec2(0.0, -10.0),
            scale: vec2(5.0, 5.0),
            rotation: 0.0,
            frame_inicial: 0,
        }
    }
}

// Tags auxiliares
pub struct FormaSimple(pub Color);
impl Default for FormaSimple {
    fn default() -> Self {
        Self(GREEN)
    }
}

// Tags Importantes
pub struct Jugador;
pub struct Escudo;
pub struct Espada;
pub struct Boton(pub String);
pub struct Demonio;
pub struct MasaOscura;
pub struct EntidadAnimable(pub String); // El parametro será el "ID"
pub struct TextoDialogo {
    pub texto: String,
    pub contador: f32,
    pub completamente_renderizado: bool
}
pub struct TextoEscala(pub u16);


// Para maquinas de estado
#[derive(Debug, PartialEq, Eq)]
pub enum JugadorEstado {
    Idle,
    Run,
    IdleJump,
    RunJump,
    Attack
}
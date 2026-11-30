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
    pub is_flip: bool
}
impl Default for SpriteData {
    fn default() -> Self {
        Self { is_flip: false }
    }
}

// Tags auxiliares
pub struct FormaSimple;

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
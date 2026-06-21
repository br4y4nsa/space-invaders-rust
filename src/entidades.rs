use std::io::{stdout, Write};
use crate::Tecla;

const ANCHO: usize = 80;
const ALTO: usize = 24;

#[derive(Clone, Copy)]
struct Posicion {
    x: usize,
    y: usize,
}

#[derive(Clone, Copy)]
struct Disparo {
    pos: Posicion,
    direccion: i32,
}

#[derive(Clone, Copy)]
struct Enemigo {
    pos: Posicion,
    activo: bool,
}

struct VectorDisparos {
    dimension: usize,
    elementos: [Disparo; 50], // Aumentado para soportar los disparos de enemigos y del jugador
}

impl VectorDisparos {
    fn new() -> Self {
        Self {
            dimension: 0,
            elementos: [Disparo { pos: Posicion { x: 0, y: 0 }, direccion: 0 }; 50],
        }
    }

    fn dim(&self) -> usize { self.dimension }

    fn add(&mut self, disparo: Disparo) {
        if self.dimension < 50 {
            self.elementos[self.dimension] = disparo;
            self.dimension += 1;
        }
    }

    pub fn remover(&mut self, indice: usize) {
        if indice < self.dimension {
            for j in indice..self.dimension.saturating_sub(1) {
                self.elementos[j] = self.elementos[j + 1];
            }
            self.dimension -= 1;
        }
    }

    fn actualizar(&mut self) {
        let mut i = 0;
        while i < self.dimension {
            let mut disparo = self.elementos[i];
            let nueva_y = disparo.pos.y as i32 + disparo.direccion;
            
            // Si el disparo sale de la pantalla, se elimina
            if nueva_y >= ALTO as i32 || nueva_y <= 0 {
                self.remover(i);
            } else {
                disparo.pos.y = nueva_y as usize;
                self.elementos[i] = disparo;
                i += 1;
            }
        }
    }
}

struct Jugador {
    pos: Posicion,
    vidas: u32,
}

impl Jugador {
    fn new() -> Self {
        Self {
            pos: Posicion { x: ANCHO / 2, y: ALTO - 2 },
            vidas: 3, // REQUISITO 3: 3 vidas iniciales
        }
    }

    fn mover(&mut self, tecla: crate::input::Tecla) {
        match tecla {
            crate::input::Tecla::FlechaIzquierda => if self.pos.x > 0 { self.pos.x -= 1; }
            crate::input::Tecla::FlechaDerecha   => if self.pos.x < ANCHO - 1 { self.pos.x += 1; }
            _ => {}
        }
    }
}

pub struct Juego {
    jugador: Jugador,
    disparos: VectorDisparos,
    enemigos: [Enemigo; 20],
    num_enemigos: usize,
    direccion_enemigos: i32,
    puntos: u32,
}

impl Juego {
    pub fn new() -> Self {
        let mut juego = Self {
            jugador: Jugador::new(),
            disparos: VectorDisparos::new(),
            enemigos: [Enemigo { pos: Posicion { x: 0, y: 0 }, activo: false }; 20],
            num_enemigos: 0,
            direccion_enemigos: 1,
            puntos: 0,
        };
        juego.crear_enemigos();
        juego
    }

    fn crear_enemigos(&mut self) {
        let inicio_x = 10;
        let espaciado = 4;

        for i in 0..8 {
            self.enemigos[self.num_enemigos] = Enemigo {
                pos: Posicion { x: inicio_x + i * espaciado, y: 3 },
                activo: true,
            };
            self.num_enemigos += 1;
        }

        for i in 0..8 {
            self.enemigos[self.num_enemigos] = Enemigo {
                pos: Posicion { x: inicio_x + i * espaciado, y: 6 },
                activo: true,
            };
            self.num_enemigos += 1;
        }
    }

    fn disparos_enemigos(&mut self) {
        use std::time::{SystemTime, UNIX_EPOCH};
        // Lógica simple pseudo-aleatoria para que los enemigos disparen sin depender de crates externas
        if let Ok(duracion) = SystemTime::now().duration_since(UNIX_EPOCH) {
            let nanos = duracion.subsec_nanos();
            if nanos % 100 < 5 { 
                let index = (nanos as usize) % self.num_enemigos;
                if self.enemigos[index].activo {
                    self.disparos.add(Disparo {
                        pos: Posicion { x: self.enemigos[index].pos.x, y: self.enemigos[index].pos.y + 1 },
                        direccion: 1, 
                    });
                }
            }
        }
    }

    fn verificar_colisiones(&mut self) {
        let mut disparos_a_remover = [false; 50];

        for i in 0..self.disparos.dim() {
            let d = self.disparos.elementos[i];

            // REQUISITO 1: Colisión disparo (jugador) vs Nave enemiga
            if d.direccion == -1 { 
                for j in 0..self.num_enemigos {
                    if self.enemigos[j].activo && d.pos.x == self.enemigos[j].pos.x && d.pos.y == self.enemigos[j].pos.y {
                        self.enemigos[j].activo = false;
                        disparos_a_remover[i] = true;
                        self.puntos += 10;
                        break;
                    }
                }
            } 
            // REQUISITO 2: Colisión disparo (enemigo) vs Nave del usuario
            else if d.direccion == 1 { 
                if d.pos.x == self.jugador.pos.x && d.pos.y == self.jugador.pos.y {
                    if self.jugador.vidas > 0 { self.jugador.vidas -= 1; }
                    disparos_a_remover[i] = true;
                }
            }
        }

        for i in (0..self.disparos.dim()).rev() {
            if disparos_a_remover[i] {
                self.disparos.remover(i);
            }
        }

        // REQUISITO 4: Colisión física naves enemigas vs nave del usuario
        for j in 0..self.num_enemigos {
            if self.enemigos[j].activo && self.enemigos[j].pos.x == self.jugador.pos.x && self.enemigos[j].pos.y >= self.jugador.pos.y {
                if self.jugador.vidas > 0 { self.jugador.vidas -= 1; }
                self.enemigos[j].activo = false; 
            }
        }
    }

    pub fn actualizar(&mut self) {
        print!("\x1B[2J\x1B[H");

        // Fin del juego si se acaban las vidas
        if self.jugador.vidas == 0 {
            print!("\n\n\tGAME OVER\n\tPuntuación Final: {}\n\n", self.puntos);
            crossterm::terminal::disable_raw_mode().ok();
            std::process::exit(0);
        }

        // Verificar si ganaste el juego
        let mut enemigos_vivos = false;
        for i in 0..self.num_enemigos {
            if self.enemigos[i].activo {
                enemigos_vivos = true;
                break;
            }
        }
        
        if !enemigos_vivos {
            print!("\n\n\t¡VICTORIA!\n\tPuntuación Final: {}\n\n", self.puntos);
            crossterm::terminal::disable_raw_mode().ok();
            std::process::exit(0);
        }

        print!("Vidas: {}  Puntos: {:04} \r\n", self.jugador.vidas, self.puntos);

        self.disparos_enemigos();
        self.verificar_colisiones();

        // Dibujar Jugador
        print!("\x1B[{};{}H▲", ALTO - 1, self.jugador.pos.x + 1);

        // Dibujar Disparos
        self.disparos.actualizar();
        for i in 0..self.disparos.dim() {
            let d = self.disparos.elementos[i];
            if d.pos.y < ALTO {
                print!("\x1B[{};{}H|", d.pos.y + 1, d.pos.x + 1);
            }
        }

        // Dibujar Enemigos
        self.mover_enemigos();
        for i in 0..self.num_enemigos {
            if self.enemigos[i].activo {
                print!("\x1B[{};{}H☻", self.enemigos[i].pos.y + 1, self.enemigos[i].pos.x + 1);
            }
        }

        let _ = stdout().flush();
    }

    pub fn dibujar(&self) {
        // La pantalla ya se redibuja en actualizar, se deja vacía para cumplir tu estructura
    }

    fn mover_enemigos(&mut self) {
        let mut borde = false;

        for i in 0..self.num_enemigos {
            if self.enemigos[i].activo {
                let nueva_x = (self.enemigos[i].pos.x as i32 + self.direccion_enemigos) as usize;
                if nueva_x == 0 || nueva_x >= ANCHO - 2 {
                    borde = true;
                    break;
                }
            }
        }

        if borde {
            self.direccion_enemigos *= -1;
            for i in 0..self.num_enemigos {
                if self.enemigos[i].activo {
                    self.enemigos[i].pos.y += 1;
                }
            }
        } else {
            for i in 0..self.num_enemigos {
                if self.enemigos[i].activo {
                    self.enemigos[i].pos.x = (self.enemigos[i].pos.x as i32 + self.direccion_enemigos) as usize;
                }
            }
        }
    }

    pub fn procesar_tecla(&mut self, tecla: Tecla) {
        match tecla {
            Tecla::FlechaIzquierda | Tecla::FlechaDerecha => {
                self.jugador.mover(tecla);
            }
            Tecla::Espacio => {
                if self.jugador.pos.y > 0 {
                    self.disparos.add(Disparo {
                        pos: Posicion { x: self.jugador.pos.x, y: self.jugador.pos.y - 1 },
                        direccion: -1,
                    });
                }
            }
            Tecla::Q => {
                crossterm::terminal::disable_raw_mode().ok();
                print!("\n¡Gracias por jugar!\n");
                std::process::exit(0);
            }
            _ => {}
        }
    }
}

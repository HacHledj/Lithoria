// Demo du moteur 3D (etape 5) : grille + joueur qui se deplace avec les fleches.

use mon_jeu_dragon::moteur3d::Moteur3D;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;

struct App {
    moteur: Option<Moteur3D>,
    window: Option<Arc<Window>>,
    joueur: (f32, f32),
    cases: Vec<(i32, i32, mon_jeu_dragon::TypeCase)>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attrs = Window::default_attributes().with_title("Lithoria 3D - demo");
            let window = Arc::new(event_loop.create_window(attrs).unwrap());
            let moteur = pollster::block_on(Moteur3D::nouveau(window.clone()));
            self.window = Some(window);
            self.moteur = Some(moteur);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(m) = self.moteur.as_mut() {
                    m.redimensionner(size);
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: ElementState::Pressed,
                        ..
                    },
                ..
            } => {
                match code {
                    KeyCode::ArrowUp => self.joueur.1 -= 1.0,
                    KeyCode::ArrowDown => self.joueur.1 += 1.0,
                    KeyCode::ArrowLeft => self.joueur.0 -= 1.0,
                    KeyCode::ArrowRight => self.joueur.0 += 1.0,
                    KeyCode::Escape => event_loop.exit(),
                    _ => {}
                }
                // Camera suit le joueur.
                if let Some(m) = self.moteur.as_mut() {
                    m.camera.target = glam::Vec3::new(self.joueur.0, 0.0, self.joueur.1);
                    m.camera.position = glam::Vec3::new(self.joueur.0, 8.0, self.joueur.1 + 8.0);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(m) = self.moteur.as_mut() {
                    m.rendre_frame(
                        &self.cases,
                        self.joueur,
                        None,
                        &[],
                        [
                            (&[][..], [0.3, 0.6, 0.2]),
                            (&[][..], [0.3, 0.6, 0.2]),
                            (&[][..], [1.0, 1.0, 1.0]),
                        ],
                        &[],
                    );
                }
                if let Some(w) = self.window.as_ref() {
                    w.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    // Grille 10x10.
    let mut cases = Vec::new();
    for x in 0..10 {
        for z in 0..10 {
            cases.push((x, z, mon_jeu_dragon::TypeCase::Herbe));
        }
    }
    let event_loop = EventLoop::new().unwrap();
    let mut app = App {
        moteur: None,
        window: None,
        joueur: (5.0, 5.0),
        cases,
    };
    event_loop.run_app(&mut app).unwrap();
}

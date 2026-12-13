// Modified by enzUI contributors. See FORK.md.
//! Window shadows survive fullscreen and theme changes without replacing live surfaces.
#![cfg(all(feature = "wayland", target_os = "linux"))]

#[path = "common/wayland_compositor.rs"]
mod compositor;
use compositor::{run, Seen};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::platform::wayland::{
    ShadowLayer, WindowAttributesExtWayland, WindowExtWayland, WindowShadow,
};
use winit::window::{Fullscreen, Window, WindowId};

fn shadow() -> WindowShadow {
    let layer =
        ShadowLayer { color: [0.0, 0.0, 0.0, 0.25], offset: (0.0, 2.0), blur: 8.0, spread: 0.0 };
    WindowShadow {
        corner_radius: 12.0,
        active: vec![layer],
        inactive: vec![layer],
        resize_border: 8.0,
    }
}

struct App {
    window: Option<Window>,
    phase: u8,
    deadline: Instant,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.window = Some(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_decorations(false)
                        .with_window_shadow(Some(shadow())),
                )
                .expect("a self-framed window"),
        );
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let window = self.window.as_ref().expect("window");
        if id != window.id() {
            return;
        }
        match (self.phase, event) {
            (0, WindowEvent::MouseInput { state: ElementState::Pressed, .. }) => {
                self.phase = 1;
                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
            },
            (1, WindowEvent::Resized(_)) if window.fullscreen().is_some() => {
                self.phase = 2;
                window.set_fullscreen(None);
            },
            (2, WindowEvent::Resized(_)) if window.fullscreen().is_none() => {
                window.set_window_shadow(None);
                window.set_window_shadow(Some(shadow()));
                self.phase = 3;
                event_loop.exit();
            },
            _ => {},
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        assert!(
            Instant::now() < self.deadline,
            "shadow lifecycle did not complete, phase {}",
            self.phase
        );
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.deadline));
    }
}

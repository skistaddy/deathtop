use crate::imports::*;

impl State {
    pub fn on_input_event<B: input::InputBackend>(
        &mut self,
        event: InputEvent<B>,
    ) {
        log!("receiving events");
        match event {
            InputEvent::Keyboard { event, .. } => {
                let code = u32::from(event.key_code());
                let pressed = matches!(event.state(), input::KeyState::Pressed);

                if code == 9 && pressed {
                    log!("escape pressed -> stopping");
                    self.loop_signal.stop();
                    return;
                }

                log!("key code={code} pressed={pressed}");
            }
            InputEvent::PointerMotion { event, .. } => {
                let (dx, dy) = (event.delta_x(), event.delta_y());
                log!("mouse delta=({dx}, {dy})");
            }
            InputEvent::PointerMotionAbsolute { event, .. } => {
                let (x, y) = (event.x(), event.y());
                log!("mouse abs=({x}, {y})");
            }
            InputEvent::PointerAxis { event, .. } => {
                let sx = event.amount(Axis::Horizontal).unwrap_or(0.0);
                let sy = event.amount(Axis::Vertical).unwrap_or(0.0);
                log!("scroll=({sx}, {sy})");
            }
            other => {
                log!("unhandled input event");
            }
        }
    }
}

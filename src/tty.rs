use crate::imports::*;

pub struct Process {
    pub pid: u32,
    pub state: bool,
    pub args: Option<Vec<String>>,
}

pub struct Tty {
    pub dev: Dev,
    pub crtc: crtc::Handle,
    pub ps: HashMap<u64, Process>,
    pub planes: HashMap<i64, MemoryRenderBuffer>,
    pub buffer: TextBuffer,
}

impl Tty {
    pub fn handle(&self) {}
}

impl State {
    pub fn add_tty(
        &mut self,
        crtc: crtc::Handle,
        output: &Output,
    ) -> Result<Tty, Box<dyn Error>> {
        let (w, h) = output.compositor.current_mode().size();
        let mut buffer = TextBuffer::new(
            &mut self.gfx.fonts,
            Metrics::new(self.config.font_size, self.config.font_size * 1.2),
        );
        let attrs = Attrs::new().family(Family::Monospace);
        buffer.set_size(Some(w as f32), Some(h as f32));
        buffer.set_text("deathtop test", &attrs, Shaping::Advanced, None);

        Ok(Tty {
            dev: output.dev,
            crtc,
            ps: HashMap::new(),
            planes: HashMap::new(),
            buffer,
        })
    }
}

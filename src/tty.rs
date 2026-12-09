use crate::*;

pub struct Process {
    pub pid: u32,
    pub state: bool,
    pub args: Option<Vec<String>>,
}

pub struct Tty {
    pub shell: PathBuf,
    pub ps: HashMap<u64, Process>,
    pub planes: HashMap<i64, MemoryRenderBuffer>,
    pub buffer: TextBuffer,
}

impl Tty {
    pub fn handle(&self) {}
}

impl State {
    pub fn tty(&mut self, dev: Dev, crtc: crtc::Handle) -> &Tty {
        self.ttys.get(&(dev, crtc)).unwrap()
    }

    pub fn add_tty(
        &mut self,
        dev: Dev,
        crtc: &crtc::Handle,
    ) -> Result<(), Box<dyn Error>> {
        let Some((w, h)) = self
            .cards
            .get_mut(&dev)
            .and_then(|c| c.surfaces.get_mut(crtc))
            .map(|o| o.current_mode().size())
        else {
            return err!("couldn't get mode size for {crtc:?}");
        };
        let mut buffer = TextBuffer::new(
            &mut self.gfx.fonts,
            Metrics::new(self.config.font_size, self.config.font_size * 1.2),
        );
        let attrs = Attrs::new().family(Family::Monospace);
        buffer.set_size(Some(w as f32), Some(h as f32));
        buffer.set_text("deathtop test", &attrs, Shaping::Advanced, None);
        let shell = User::from_uid(Uid::current())
            .unwrap_or(None)
            .map(|u| u.shell)
            .unwrap_or_else(|| "/bin/sh".into());

        let tty = Tty {
            shell,
            ps: HashMap::new(),
            planes: HashMap::new(),
            buffer,
        };
        self.ttys.insert((dev, *crtc), tty);
        Ok(())
    }
}

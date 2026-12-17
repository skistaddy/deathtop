use crate::*;

#[derive(Debug)]
pub struct Process {
    pub pid: u32,
    pub state: bool,
    pub args: Option<Vec<String>>,
}

#[derive(Debug)]
pub struct Tty {
    pub pty: OpenptyResult,
    pub ps: HashMap<u64, Process>,
    pub planes: HashMap<i64, MemoryRenderBuffer>,
    pub attrs: Attrs<'static>,
    pub buffer: TextBuffer,
}

impl State {
    pub fn on_stdout(
        &mut self,
        dev: &Dev,
        crtc: crtc::Handle,
        stdout: String,
    ) -> Result<(), Box<dyn Error>> {
        let surface = &mut self
            .cards
            .get_mut(dev)
            .unwrap()
            .surfaces
            .get_mut(&crtc)
            .unwrap();
        surface.tty.buffer.set_text(
            &stdout,
            &surface.tty.attrs,
            Shaping::Advanced,
            None,
        );
        surface
            .tty
            .buffer
            .shape_until_scroll(&mut self.gfx.fonts, false);
        surface.render(&mut self.gfx)?;
        Ok(())
    }

    pub fn new_tty(
        &mut self,
        dev: Dev,
        crtc: &crtc::Handle,
        mode: (u16, u16),
    ) -> Result<Tty, Box<dyn Error>> {
        let attrs = Attrs::new().family(Family::Monospace);
        let mut buffer = TextBuffer::new(
            &mut self.gfx.fonts,
            Metrics::new(self.config.font_size, self.config.font_size * 1.2),
        );
        buffer.set_size(Some(mode.0 as f32), Some(mode.1 as f32));

        let path = User::from_uid(Uid::current())
            .unwrap_or(None)
            .map(|u| u.shell)
            .unwrap_or_else(|| "/bin/sh".into());
        let pty = openpty(None, None)?;
        fcntl(&pty.master, FcntlArg::F_SETFL(OFlag::O_NONBLOCK))?;
        unsafe {
            Command::new(&path)
                .stdin(Stdio::from(pty.slave.try_clone()?))
                .stdout(Stdio::from(pty.slave.try_clone()?))
                .stderr(Stdio::from(pty.slave.try_clone()?))
                .pre_exec(|| {
                    setsid()?; // gives terminal job control
                    if ioctl(0, TIOCSCTTY, 0) == -1 {
                        Err(IoError::last_os_error())
                    } else {
                        Ok(())
                    }
                })
                .spawn()?
        };
        log!("{path:?} spawned");

        let source = Generic::new(
            File::from(pty.master.try_clone()?),
            Interest {
                readable: true,
                writable: false,
            },
            CalloopMode::Level,
        );
        let crtc = *crtc;
        self.handle.insert_source(source, move |_, file, state| {
            let mut stdout = Vec::new();
            match (&**file).read_to_end(&mut stdout) {
                Ok(_) => {}
                Err(e) => {
                    if e.kind() != ErrorKind::WouldBlock {
                        return Err(e);
                    }
                }
            }
            let stdstr = String::from_utf8_lossy(&stdout).into();
            state.on_stdout(&dev.clone(), crtc, stdstr);
            Ok(PostAction::Continue)
        })?;

        let tty = Tty {
            pty,
            ps: HashMap::new(),
            planes: HashMap::new(),
            attrs,
            buffer,
        };
        Ok(tty)
    }
}

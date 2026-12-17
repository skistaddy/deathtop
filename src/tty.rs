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
    pub buffer: TextBuffer,
}

impl State {
    pub fn on_stdout(&mut self, stdout: String) {
        log!("stdout: {}", stdout);
    }

    pub fn add_tty(
        &mut self,
        dev: Dev,
        crtc: &crtc::Handle,
    ) -> Result<(), Box<dyn Error>> {
        let (w, h) = self.cards[&dev].surfaces[crtc].current_mode().size();
        let mut buffer = TextBuffer::new(
            &mut self.gfx.fonts,
            Metrics::new(self.config.font_size, self.config.font_size * 1.2),
        );
        buffer.set_size(Some(w as f32), Some(h as f32));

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
                .spawn()
        }?;

        let source = Generic::new(
            File::from(pty.master.try_clone()?),
            Interest {
                readable: true,
                writable: false,
            },
            CalloopMode::Level,
        );
        self.handle.insert_source(source, |_, file, state| {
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
            state.on_stdout(stdstr);
            Ok(PostAction::Continue)
        })?;

        let tty = Tty {
            pty,
            ps: HashMap::new(),
            planes: HashMap::new(),
            buffer,
        };
        self.ttys.insert((dev, *crtc), tty);
        Ok(())
    }
}

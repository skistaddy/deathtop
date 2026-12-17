use crate::*;

pub type Compositor =
    DrmCompositor<DumbAllocator, DrmDeviceFd, (), DrmDeviceFd>;

#[derive(Debug)]
pub struct Surface {
    pub compositor: Compositor,
    pub tty: Tty,
}

#[derive(Debug)]
pub struct Card {
    pub dev: Dev,
    pub fd: DrmDeviceFd,
    pub drm: DrmDevice,
    pub gbm: Option<GbmDevice<DrmDevice>>,
    pub surfaces: HashMap<crtc::Handle, Surface>,
    pub token: RegistrationToken,
}

impl State {
    pub fn get_surface(
        &mut self,
        dev: &Dev,
        connector: &connector::Handle,
    ) -> Result<(crtc::Handle, Surface), Box<dyn Error>> {
        let card = self.cards.get_mut(dev).expect("couldn't access card");
        let fd = &card.fd;
        let surfaces = &card.surfaces;
        let info = fd.clone().resource_handles()?;
        let Ok(conn) = fd.get_connector(*connector, false) else {
            return err!("couldn't access connector {connector:?}");
        };
        if conn.state() != connector::State::Connected {
            return err!(
                "{:?} {:?} wasn't connected",
                conn.interface(),
                conn.interface_id()
            );
        }
        log!(
            "connected to {:?} {:?}",
            conn.interface(),
            conn.interface_id()
        );

        let Some(crtc) = conn
            .current_encoder()
            .and_then(|e| fd.get_encoder(e).ok())
            .and_then(|e| e.crtc())
            .filter(|c| !surfaces.contains_key(c))
            .or_else(|| {
                conn.encoders()
                    .iter()
                    .filter_map(|e| fd.get_encoder(*e).ok())
                    .flat_map(|e| info.filter_crtcs(e.possible_crtcs()))
                    .find(|c| !surfaces.contains_key(c))
            })
        else {
            return err!("no matching crtc for connector {connector:?}");
        };

        let Some(mode) = conn
            .modes()
            .iter()
            .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
            .or_else(|| conn.modes().first())
        else {
            return err!("no modes for connector {connector:?}");
        };
        let mode = *mode;

        let device = &mut card.drm;
        let Ok(surface) = device.create_surface(crtc, mode, &[*connector])
        else {
            return err!("couldn't create drmsurface");
        };

        let (w, h) = mode.size();
        let output_mode_source = OutputModeSource::Static {
            size: Size::new(w as i32, h as i32),
            scale: Scale { x: 1.0, y: 1.0 },
            transform: Normal,
        };
        let allocator = DumbAllocator::new(fd.clone());
        let cursor_size = device.cursor_size();
        let formats = [
            Format {
                code: Argb8888,
                modifier: Invalid,
            },
            Format {
                code: Xrgb8888,
                modifier: Invalid,
            },
        ];
        let Ok(compositor) = Compositor::new(
            output_mode_source,
            surface,
            None,
            allocator,
            fd.clone(),
            [Argb8888, Xrgb8888],
            formats,
            cursor_size,
            None,
        ) else {
            return err!("failed to create compositor");
        };
        let tty = self.new_tty(*dev, &crtc, mode.size())?;
        let surface = Surface { compositor, tty };

        Ok((crtc, surface))
    }

    pub fn get_surfaces(&mut self, dev: Dev) -> Result<(), Box<dyn Error>> {
        let fd = self.cards[&dev].fd.clone();
        let info = fd.resource_handles()?;
        let mut surfaces = HashMap::<crtc::Handle, Surface>::new();

        for connector in info.connectors() {
            let (handle, surface) = match self.get_surface(&dev, connector) {
                Ok((h, s)) => (h, s),
                Err(e) => {
                    log!("{e}");
                    continue;
                }
            };
            surfaces.insert(handle, surface);
        }

        self.cards.get_mut(&dev).unwrap().surfaces = surfaces;
        Ok(())
    }

    pub fn on_drm_event(&mut self, dev: Dev, event: DrmEvent) {
        match event {
            DrmEvent::VBlank(crtc) => {
                if let Some(surface) = self
                    .cards
                    .get_mut(&dev)
                    .and_then(|card| card.surfaces.get_mut(&crtc))
                {
                    surface.compositor.frame_submitted();
                    log!("surface flipped");
                }
            }
            DrmEvent::Error(err) => {
                log!("{err:?}");
            }
        }
    }

    pub fn add_card(
        &mut self,
        dev: Dev,
        device_path: PathBuf,
    ) -> Result<(), Box<dyn Error>> {
        let file = self
            .session
            .open(&device_path, OFlags::RDWR | OFlags::CLOEXEC)?;
        let device_fd = DeviceFd::from(file);
        let fd = DrmDeviceFd::new(device_fd);
        let (device, notifier) = DrmDevice::new(fd.clone(), false)?;
        let token =
            self.handle
                .insert_source(notifier, move |event, _, state| {
                    state.on_drm_event(dev, event);
                })?;

        let card = Card {
            dev,
            fd,
            drm: device,
            gbm: None,
            surfaces: HashMap::new(),
            token,
        };
        self.cards.insert(dev, card);
        log!("drm card added {device_path:?}");
        self.get_surfaces(dev)?;
        Ok(())
    }
}

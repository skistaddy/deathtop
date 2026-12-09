use crate::*;

pub type Compositor =
    DrmCompositor<DumbAllocator, DrmDeviceFd, (), DrmDeviceFd>;

pub struct Output {
    pub compositor: Compositor,
    pub dev: Dev,
    pub tty: Option<Tty>,
}

pub struct Card {
    pub dev: Dev,
    pub fd: DrmDeviceFd,
    pub drm: DrmDevice,
    pub gbm: Option<GbmDevice<DrmDevice>>,
    pub surfaces: HashMap<crtc::Handle, Output>,
    pub token: RegistrationToken,
}

impl Card {
    pub fn get_surface(
        &mut self,
        connector: &connector::Handle,
    ) -> Result<(crtc::Handle, Output), Box<dyn Error>> {
        let device = &mut self.drm;
        let info = self.fd.clone().resource_handles()?;
        let Ok(conn) = self.fd.get_connector(*connector, false) else {
            let err = format!("couldn't access connector {connector:?}");
            return Err(err.into());
        };
        if conn.state() != connector::State::Connected {
            return Err(format!(
                "connector {:?} {:?} wasn't connected",
                conn.interface(),
                conn.interface_id()
            )
            .into());
        }
        log!(
            "connected to {:?} {:?}",
            conn.interface(),
            conn.interface_id()
        );

        let Some(crtc) = conn
            .current_encoder()
            .and_then(|e| self.fd.get_encoder(e).ok())
            .and_then(|e| e.crtc())
            .filter(|c| !self.surfaces.contains_key(c))
            .or_else(|| {
                conn.encoders()
                    .iter()
                    .filter_map(|e| self.fd.get_encoder(*e).ok())
                    .flat_map(|e| info.filter_crtcs(e.possible_crtcs()))
                    .find(|c| !self.surfaces.contains_key(c))
            })
        else {
            return Err(format!(
                "no matching crtc for connector {connector:?}"
            )
            .into());
        };

        let Some(mode) = conn
            .modes()
            .iter()
            .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
            .or_else(|| conn.modes().first())
        else {
            return Err(format!("no modes for connector {connector:?}").into());
        };

        let Ok(surface) = device.create_surface(crtc, *mode, &[*connector])
        else {
            return Err("couldn't create drmsurface".into());
        };

        let (w, h) = mode.size();
        let output_mode_source = OutputModeSource::Static {
            size: Size::new(w as i32, h as i32),
            scale: Scale { x: 1.0, y: 1.0 },
            transform: Normal,
        };
        let allocator = DumbAllocator::new(self.fd.clone());
        let cursor_size = device.cursor_size();
        let Ok(compositor) = Compositor::new(
            output_mode_source,
            surface,
            None,
            allocator,
            self.fd.clone(),
            [Xrgb8888],
            [Format {
                code: Xrgb8888,
                modifier: Invalid,
            }],
            cursor_size,
            None,
        ) else {
            return Err("failed to create compositor".into());
        };

        let output = Output {
            compositor,
            dev: self.dev,
            tty: None,
        };

        Ok((crtc, output))
    }

    pub fn get_surfaces(&mut self) -> Result<(), Box<dyn Error>> {
        let fd = self.fd.clone();
        let info = fd.resource_handles()?;
        let mut surfaces = HashMap::<crtc::Handle, Output>::new();

        for connector in info.connectors() {
            let (handle, output) = match self.get_surface(connector) {
                Ok((h, o)) => (h, o),
                Err(e) => {
                    log!("{e}");
                    continue;
                }
            };
            surfaces.insert(handle, output);
        }

        self.surfaces = surfaces;
        Ok(())
    }
}

impl State {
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
    ) -> Result<(Dev, Card), Box<dyn Error>> {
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
        log!("drm card added {device_path:?}");
        Ok((dev, card))
    }
}

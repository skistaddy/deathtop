use crate::imports::*;

pub type Output = DrmCompositor<DumbAllocator, DrmDeviceFd, (), DrmDeviceFd>;

pub struct Card {
    pub drm: DrmDevice,
    pub gbm: Option<GbmDevice<DrmDevice>>,
    pub surfaces: HashMap<crtc::Handle, Output>,
    pub token: RegistrationToken,
}

pub fn get_surfaces(
    device: &mut DrmDevice,
) -> Result<HashMap<crtc::Handle, Output>, Box<dyn Error>> {
    let fd = device.device_fd().clone();
    let mut alloc = DumbAllocator::new(fd.clone());
    let info = fd.resource_handles()?;
    let mut surfaces = HashMap::<crtc::Handle, Output>::new();

    for handle in info.connectors() {
        let Ok(conn) = fd.get_connector(*handle, false) else {
            log!("couldn't access connector {handle:?}");
            continue;
        };
        if conn.state() != connector::State::Connected {
            log!("connector {handle:?} disconnected");
            continue;
        }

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
            log!("no matching crtc for connector {handle:?}");
            continue;
        };

        let Some(mode) = conn
            .modes()
            .iter()
            .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
            .or_else(|| conn.modes().first())
        else {
            log!("no modes for connector {handle:?}");
            continue;
        };

        let Ok(surface) = device.create_surface(crtc, *mode, &[*handle]) else {
            log!("couldn't create drmsurface");
            continue;
        };

        let (w, h) = mode.size();
        let output_mode_source = OutputModeSource::Static {
            size: Size::new(w as i32, h as i32),
            scale: Scale { x: 1.0, y: 1.0 },
            transform: Normal,
        };
        let allocator = DumbAllocator::new(fd.clone());
        let cursor_size = device.cursor_size();
        let Ok(compositor) = Output::new(
            output_mode_source,
            surface,
            None,
            allocator,
            fd.clone(),
            [Xrgb8888],
            [Format {
                code: Xrgb8888,
                modifier: Invalid,
            }],
            cursor_size,
            None,
        ) else {
            log!("failed to create compositor");
            continue;
        };

        surfaces.insert(crtc, compositor);
    }

    Ok(surfaces)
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
                    surface.frame_submitted();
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
        id: Dev,
        device_path: PathBuf,
    ) -> Result<(), Box<dyn Error>> {
        let fd = self
            .session
            .open(&device_path, OFlags::RDWR | OFlags::CLOEXEC)?;
        let device_fd = DeviceFd::from(fd);
        let path = DrmDeviceFd::new(device_fd);
        let (mut device, notifier) = DrmDevice::new(path, false)?;
        let surfaces = get_surfaces(&mut device)?;
        let token =
            self.handle
                .insert_source(notifier, move |event, _, state| {
                    state.on_drm_event(id, event);
                })?;

        self.cards.insert(
            id,
            Card {
                drm: device,
                gbm: None,
                surfaces,
                token,
            },
        );
        log!("drm card added {device_path:?}");
        Ok(())
    }
}

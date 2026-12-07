use crate::imports::*;

pub struct Surface {
    pub surface: DrmSurface,
    pub db: DumbBuffer,
    pub fb: DumbFramebuffer,
    pub flipping: bool,
}

pub struct Card {
    pub drm: DrmDevice,
    pub gbm: Option<GbmDevice<DrmDevice>>,
    pub surfaces: HashMap<crtc::Handle, Surface>,
    pub token: RegistrationToken,
}

pub fn get_surfaces(
    device: &mut DrmDevice,
) -> Result<HashMap<crtc::Handle, Surface>, Box<dyn Error>> {
    let fd = device.device_fd().clone();
    let mut alloc = DumbAllocator::new(fd.clone());
    let info = fd.resource_handles()?;
    let mut surfaces = HashMap::<crtc::Handle, Surface>::new();

    for handle in info.connectors() {
        let Ok(conn) = fd.get_connector(*handle, false) else {
            continue;
        };
        if conn.state() != connector::State::Connected {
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
            continue;
        };

        let mode = conn
            .modes()
            .iter()
            .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
            .or_else(|| conn.modes().first())
            .ok_or("no modes for connector")?;

        let surface = device
            .create_surface(crtc, *mode, &[*handle])
            .expect("couldn't create drmsurface");

        let (w, h) = mode.size();
        let Ok(db) =
            // Invalid = no explicit modifier, driver assumes the layout
            alloc.create_buffer(w as u32, h as u32, Xrgb8888, &[Invalid])
        else {
            continue;
        };
        let Ok(fb) = framebuffer_from_dumb_buffer(&fd, &db, false) else {
            continue;
        };

        surfaces.insert(
            crtc,
            Surface {
                surface,
                db,
                fb,
                flipping: false,
            },
        );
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
                    log!("surface flipped");
                    surface.flipping = false;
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

        for s in surfaces.values() {
            let handle = s.surface.plane();
            let (w, h) = s.surface.current_mode().size();

            let plane = PlaneState {
                handle,
                config: Some(PlaneConfig {
                    src: Rectangle::from_size(Size::new(w as f64, h as f64)),
                    dst: Rectangle::from_size(Size::new(w as i32, h as i32)),
                    transform: Normal,
                    alpha: 1.0,
                    damage_clips: None,
                    fb: *s.fb.as_ref(),
                    fence: None,
                }),
            };
            if let Err(e) = s.surface.commit([plane], true) {
                log!("first commit to {id:?} failed: {e:?}");
            }
        }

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

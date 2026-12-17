use crate::*;

static DEBUG: AtomicBool = AtomicBool::new(false);
pub fn debug() -> bool {
    DEBUG.load(Relaxed)
}

#[derive(Debug)]
pub struct State {
    pub config: Config,
    pub loop_signal: LoopSignal,
    pub handle: LoopHandle<'static, State>,
    pub session: LibSeatSession,
    pub cards: HashMap<Dev, Card>,
    pub gfx: Gfx,
    pub ttys: HashMap<(Dev, crtc::Handle), Tty>,
    pub active: Option<(Dev, crtc::Handle)>,
}

impl State {
    pub fn on_udev_event(
        &mut self,
        event: UdevEvent,
    ) -> Result<(), Box<dyn Error>> {
        match event {
            UdevEvent::Added { device_id, path } => {
                let (id, mut card) =
                    self.add_card(device_id, path.to_path_buf())?;
                card.get_surfaces()?;
                self.cards.insert(id, card);
                let handles: Vec<_> =
                    self.cards[&id].surfaces.keys().copied().collect();
                for handle in handles {
                    if let Err(e) = self.add_tty(device_id, &handle) {
                        log!("{e}");
                    }
                }
                self.init(device_id)?;
            }
            UdevEvent::Changed { device_id } => {
                {
                    let Some(card) = self.cards.get_mut(&device_id) else {
                        return Ok(());
                    };
                    card.get_surfaces()?;
                }
                self.init(device_id)?;
            }
            UdevEvent::Removed { device_id } => {
                let Some(card) = self.cards.remove(&device_id) else {
                    return Ok(());
                };
                self.handle.remove(card.token);
            }
        }

        Ok(())
    }

    pub fn pause(&mut self) {
        for card in self.cards.values_mut() {
            card.drm.pause();
        }
    }

    pub fn activate(&mut self) {
        for card in self.cards.values_mut() {
            if let Err(e) = card.drm.activate(card.drm.is_active()) {
                log!("error reactivating card: {e:?}");
            }
        }
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    DEBUG.store(config.debug, Relaxed);

    let (session, notifier) = match LibSeatSession::new() {
        Ok(tuple) => {
            log!("seat granted");
            tuple
        }
        Err(_) => {
            return err!("seat denied");
        }
    };
    let mut event_loop: EventLoop<'static, State> = EventLoop::try_new()?;
    log!("event loop started");
    let loop_signal = event_loop.get_signal();

    let mut state = State {
        config,
        loop_signal,
        handle: event_loop.handle(),
        session,
        cards: HashMap::<Dev, Card>::new(),
        gfx: Gfx::new()?,
        ttys: HashMap::<(Dev, crtc::Handle), Tty>::new(),
        active: None,
    };

    event_loop.handle().insert_source(
        notifier,
        |event, _, state| match event {
            smithay::backend::session::Event::PauseSession => {
                state.pause();
            }
            smithay::backend::session::Event::ActivateSession => {
                state.activate();
            }
        },
    )?;

    let udev_backend = UdevBackend::new(state.session.seat())?;
    for (device_id, path) in udev_backend.device_list() {
        state.on_udev_event(UdevEvent::Added {
            device_id,
            path: path.to_path_buf(),
        })?;
    }
    event_loop
        .handle()
        .insert_source(udev_backend, |event, _, state| {
            state.on_udev_event(event);
        })?;

    let mut libinput_context =
        Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(
            LibinputSessionInterface::from(state.session.clone()),
        );
    let _ = libinput_context.udev_assign_seat(&state.session.seat());
    let libinput_backend = LibinputInputBackend::new(libinput_context);

    event_loop.handle().insert_source(
        libinput_backend,
        |event, _, state| {
            state.on_input_event(event);
        },
    )?;

    event_loop.run(None, &mut state, |_| {})?;
    Ok(())
}

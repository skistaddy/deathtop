use crate::imports::*;

pub struct Pixman {
    pub pixman: PixmanRenderer,
    pub fonts: FontSystem,
    pub cache: SwashCache,
}

impl Pixman {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let pixman = PixmanRenderer::new()?;
        log!("renderer initialized");
        let fonts = FontSystem::new();
        log!("fonts cached");
        let cache = SwashCache::new();

        Ok(Self {
            pixman,
            fonts,
            cache,
        })
    }
}

impl State {
    pub fn init(&mut self, dev: Dev) -> Result<(), Box<dyn Error>> {
        let Some(card) = self.cards.get_mut(&dev) else {
            return Ok(());
        };
        for surface in card.surfaces.values_mut() {
            let mut dmabuf = surface.db.export()?;
            let mut target = self.renderer.pixman.bind(&mut dmabuf)?;
            let size = target.size().to_logical(1, Normal).to_physical(1);
            let rect = Rectangle::from_size(size);
            let mut frame =
                self.renderer.pixman.render(&mut target, size, Normal)?;
            frame.clear(Color32F::new(0.7, 0.4, 1.0, 1.0), &[rect])?;
            frame.finish()?;
            let plane = PlaneState {
                handle: surface.surface.plane(),
                config: Some(PlaneConfig {
                    src: rect
                        .to_logical(1)
                        .to_buffer(1, Normal, &size.to_logical(1))
                        .to_f64(),
                    dst: rect,
                    transform: Normal,
                    alpha: 1.0,
                    damage_clips: None,
                    fb: *surface.fb.as_ref(),
                    fence: None,
                }),
            };
            log!("flipping...");
            surface.flipping = true;
            surface.surface.page_flip([plane], true)?;
        }
        Ok(())
    }
}

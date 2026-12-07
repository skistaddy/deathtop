use crate::imports::*;

pub struct Pixman {
    pub pixman: PixmanRenderer,
    pub fonts: FontSystem,
    pub cache: SwashCache,
}

impl Pixman {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let pixman = PixmanRenderer::new()?;
        let fonts = FontSystem::new();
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
            let mut frame =
                self.renderer.pixman.render(&mut target, size, Normal)?;
            frame.clear(
                Color32F::new(0.7, 0.4, 1.0, 1.0),
                &[Rectangle::from_size(size)],
            )?;
            frame.finish()?;
        }
        Ok(())
    }
}

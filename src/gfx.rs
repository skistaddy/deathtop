use crate::*;

#[derive(Debug)]
pub struct Gfx {
    pub pixman: PixmanRenderer,
    pub fonts: FontSystem,
    pub cache: SwashCache,
}

impl Gfx {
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
    pub fn render(&mut self, dev: Dev, crtc: &crtc::Handle) {
        let surface = &self.cards[&dev].surfaces[crtc];
    }

    pub fn init(&mut self, dev: Dev) -> Result<(), Box<dyn Error>> {
        let Some(card) = self.cards.get_mut(&dev) else {
            return Ok(());
        };

        for surface in card.surfaces.values_mut() {
            let size = surface.compositor.current_mode().size();
            let color = Color32F::new(0.7, 0.4, 1.0, 1.0);

            let fill = SolidColorRenderElement::new(
                Id::new(),
                Rectangle::from_size(Size::new(size.0.into(), size.1.into())),
                0,
                color,
                Kind::Unspecified,
            );
            surface.compositor.render_frame(
                &mut self.gfx.pixman,
                &[fill],
                color,
                FrameFlags::DEFAULT,
            )?;
            surface.compositor.queue_frame(())?;
        }
        Ok(())
    }
}

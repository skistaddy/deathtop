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

fn drawer(
    pixels: &mut [u8],
    width: u32,
    height: u32,
) -> impl FnMut(i32, i32, u32, u32, Color) {
    log!("inside drawer");
    move |x, y, w, h, color| {
        if color.a() == 0 {
            return;
        }
        for dy in 0..h as i32 {
            for dx in 0..w as i32 {
                let px = x + dx;
                let py = y + dy;

                if px >= 0 && py >= 0 && px < width as i32 && py < height as i32
                {
                    let idx = ((py as u32 * width + px as u32) * 4) as usize;

                    let pixel = if cfg!(target_endian = "little") {
                        [color.b(), color.g(), color.r(), color.a()]
                    } else {
                        [color.a(), color.r(), color.g(), color.b()]
                    };
                    pixels[idx..idx + 4].copy_from_slice(&pixel);
                }
            }
        }
    }
}

impl Surface {
    pub fn render(&mut self, gfx: &mut Gfx) -> Result<(), Box<dyn Error>> {
        let textbuffer = &mut self.tty.buffer;
        let (width, height) = &self.compositor.current_mode().size();
        let (width, height) = (*width as usize, *height as usize);
        let mut pixels = vec![0u8; width * height * 4];
        let color = Color::rgb(0xFF, 0xFF, 0xFF);

        textbuffer.draw(
            &mut gfx.fonts,
            &mut gfx.cache,
            color,
            drawer(&mut pixels, width as u32, height as u32),
        );
        let buffer = MemoryRenderBuffer::from_slice(
            &pixels,
            Argb8888,
            (width as i32, height as i32),
            1,      // scale
            Normal, // transform
            None,
        );
        let element = MemoryRenderBufferRenderElement::from_buffer(
            &mut gfx.pixman,
            Point::<f64, Physical>::from((0.0, 0.0)),
            &buffer,
            None, // alpha
            None, // src
            None, // size
            Kind::Unspecified,
        )?;

        self.compositor.render_frame(
            &mut gfx.pixman,
            &[element],
            Color32F::new(0.0, 0.0, 0.0, 0.0),
            FrameFlags::DEFAULT,
        )?;
        self.compositor.queue_frame(())?;

        Ok(())
    }
}

impl State {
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

pub mod app;
pub mod args;
pub mod config;
pub mod drm;
pub mod gfx;
pub mod input;
pub mod tty;

pub use {
    crate::app::*,
    crate::args::Args,
    crate::config::*,
    crate::drm::*,
    crate::gfx::*,
    crate::input::*,
    crate::tty::*,
    clap::{Parser, Subcommand},
    cosmic_text::{
        Attrs, Buffer as TextBuffer, Color, Family, FontSystem, Metrics,
        Renderer as CosmicRenderer, Shaping, SwashCache,
    },
    nix::unistd::{Uid, User},
    rustix::fs::{Dev, OFlags},
    smithay::{
        backend::{
            allocator::{
                Format, Fourcc::*, Modifier::*, dumb::*, gbm::GbmDevice,
            },
            drm::{compositor::*, dumb::*, *},
            input::{
                AbsolutePositionEvent, Axis, InputBackend, InputEvent,
                KeyState, KeyboardKeyEvent, PointerAxisEvent,
                PointerMotionEvent,
            },
            libinput::{LibinputInputBackend, LibinputSessionInterface},
            renderer::{
                Bind, Color32F, Frame, Renderer, Texture,
                damage::OutputDamageTracker,
                element::{
                    Id, Kind,
                    memory::{
                        MemoryRenderBuffer, MemoryRenderBufferRenderElement,
                    },
                    solid::SolidColorRenderElement,
                },
                pixman::*,
            },
            session::{
                Event, Session,
                libseat::{LibSeatSession, LibSeatSessionNotifier},
            },
            udev::{UdevBackend, UdevEvent},
        },
        output::OutputModeSource,
        reexports::{
            calloop::{EventLoop, LoopHandle, LoopSignal, RegistrationToken},
            drm::{
                buffer,
                control::{
                    Device as ControlDevice, Mode, ModeTypeFlags,
                    ResourceHandles, connector, crtc,
                },
            },
            input::Libinput,
        },
        utils::{DeviceFd, Point, Rectangle, Scale, Size, Transform::*},
    },
    std::collections::HashMap,
    std::error::Error,
    std::path::{Path, PathBuf},
    std::process::ExitCode,
    std::sync::atomic::{AtomicBool, Ordering::Relaxed},
    std::time::{SystemTime, UNIX_EPOCH},
};

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        if debug() {
            let ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis();
            print!(
                "{:02}:{:02}:{:02}.{:03} ",
                ms / 3_600_000 % 24,
                ms / 60_000 % 60,
                ms / 1000 % 60,
                ms % 1000,
            );
            println!($($arg)*);
        }
    }};
}

#[macro_export]
macro_rules! err {
    ($($arg:tt)*) => {{
        #[cfg(debug_assertions)]
        Err(format!($($arg)*).into())
    }};
}

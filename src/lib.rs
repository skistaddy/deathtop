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
    nix::{
        fcntl::{FcntlArg, OFlag, fcntl},
        libc::{TIOCSCTTY, cc_t, ioctl},
        pty::{OpenptyResult, PtyMaster, Winsize, openpty},
        sys::termios::{
            ControlFlags, InputFlags, LocalFlags, OutputFlags, Termios,
            tcgetattr,
        },
        unistd::{Pid, Uid, User, setsid},
    },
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
            calloop::{
                EventLoop, Interest, LoopHandle, LoopSignal,
                Mode as CalloopMode, PostAction, RegistrationToken,
                generic::Generic,
            },
            drm::{
                buffer,
                control::{
                    Device as ControlDevice, Mode, ModeTypeFlags,
                    ResourceHandles, connector, crtc,
                },
            },
            input::Libinput,
        },
        utils::{
            DeviceFd, Physical, Point, Rectangle, Scale, Size, Transform::*,
        },
    },
    std::{
        collections::HashMap,
        error::Error,
        fs::File,
        io::{Error as IoError, ErrorKind, Read},
        os::{
            fd::{AsFd, OwnedFd},
            unix::process::CommandExt,
        },
        path::{Path, PathBuf},
        process::{Command, ExitCode, Stdio},
        sync::atomic::{AtomicBool, Ordering::Relaxed},
        time::{SystemTime, UNIX_EPOCH},
    },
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
                "{:02}:{:02}:{:02}.{:04} ",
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

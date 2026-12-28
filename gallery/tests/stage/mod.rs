//! Draws one page of the gallery without a screen.

use std::rc::Rc;
use std::time::Duration;

use bevelry_gallery::{FONT, Page, Stage, Theme, ThemeName};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, PlatformError, Rgba8Pixel, SharedPixelBuffer};

/// The picture of a window.
pub type Picture = SharedPixelBuffer<Rgba8Pixel>;

struct NoScreen;

impl Platform for NoScreen {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }

    // The clock does not move, so an animation or a cursor cannot change a
    // picture.
    fn duration_since_start(&self) -> Duration {
        Duration::ZERO
    }
}

/// A theme and its form.
#[derive(Clone, Copy)]
pub struct Look {
    pub name: &'static str,
    pub theme: ThemeName,
    pub dark: bool,
}

/// Each look that has a picture.
pub const LOOKS: [Look; 3] = [
    Look {
        name: "aero",
        theme: ThemeName::Aero,
        dark: false,
    },
    Look {
        name: "aero-dark",
        theme: ThemeName::Aero,
        dark: true,
    },
    Look {
        name: "windows-98",
        theme: ThemeName::Windows98,
        dark: false,
    },
];

/// Opens one page. The size is in pixels.
pub fn open(page: Page, look: Look, width: u32, height: u32) -> Stage {
    // The platform belongs to the thread. A second call on the same thread
    // gives an error that has no effect.
    let _ = slint::platform::set_platform(Box::new(NoScreen));
    let stage = Stage::new().expect("the stage opens");
    let theme = stage.global::<Theme<'_>>();
    theme.set_font_family(FONT.into());
    theme.set_name(look.theme);
    theme.set_dark(look.dark);
    stage.set_page(page);
    stage.show().expect("the stage shows");
    stage.window().set_size(PhysicalSize::new(width, height));
    stage
}

/// Draws the window.
pub fn draw(stage: &Stage) -> Picture {
    slint::platform::update_timers_and_animations();
    stage.window().take_snapshot().expect("the stage draws")
}

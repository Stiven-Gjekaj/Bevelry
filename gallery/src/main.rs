//! Opens the gallery window.

use bevelry_gallery::{FONT, Gallery, ResizeEdge, Theme};
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;
use slint::winit_030::winit::window::ResizeDirection;

fn main() -> Result<(), slint::PlatformError> {
    let gallery = Gallery::new()?;
    gallery.global::<Theme<'_>>().set_font_family(FONT.into());

    let window = gallery.as_weak();
    gallery.on_start_resize(move |edge| {
        let Some(gallery) = window.upgrade() else {
            return;
        };
        // A system that cannot resize a window by a drag ignores the request.
        let _ = gallery
            .window()
            .with_winit_window(|w| w.drag_resize_window(direction(edge)));
    });
    gallery.on_quit(|| {
        let _ = slint::quit_event_loop();
    });
    gallery.run()
}

fn direction(edge: ResizeEdge) -> ResizeDirection {
    match edge {
        ResizeEdge::North => ResizeDirection::North,
        ResizeEdge::South => ResizeDirection::South,
        ResizeEdge::East => ResizeDirection::East,
        ResizeEdge::West => ResizeDirection::West,
        ResizeEdge::NorthEast => ResizeDirection::NorthEast,
        ResizeEdge::NorthWest => ResizeDirection::NorthWest,
        ResizeEdge::SouthEast => ResizeDirection::SouthEast,
        ResizeEdge::SouthWest => ResizeDirection::SouthWest,
    }
}

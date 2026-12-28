//! Uses the widgets with a pointer and a keyboard, and looks at the result.
//! The screenshot tests hold a widget in a state. These tests show that the
//! pointer and the keyboard bring the widget to the same state.

mod stage;

use bevelry_gallery::Page;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, SharedString};
use stage::{LOOKS, Picture, draw, open};

type Stage = bevelry_gallery::Stage;

fn send(stage: &Stage, event: WindowEvent) {
    stage.window().dispatch_event(event);
    // A handler for a change runs with the timers.
    slint::platform::update_timers_and_animations();
}

fn move_to(stage: &Stage, x: f32, y: f32) {
    send(
        stage,
        WindowEvent::PointerMoved {
            position: LogicalPosition::new(x, y),
        },
    );
}

fn press(stage: &Stage, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    move_to(stage, x, y);
    send(
        stage,
        WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        },
    );
}

fn release(stage: &Stage, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    send(
        stage,
        WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        },
    );
}

fn click(stage: &Stage, x: f32, y: f32) {
    press(stage, x, y);
    release(stage, x, y);
}

fn leave(stage: &Stage) {
    send(stage, WindowEvent::PointerExited);
}

fn key(stage: &Stage, text: impl Into<SharedString>) {
    let text = text.into();
    send(stage, WindowEvent::KeyPressed { text: text.clone() });
    send(stage, WindowEvent::KeyReleased { text });
}

/// The pixels of a part of a picture.
fn part(picture: &Picture, x: u32, y: u32, width: u32, height: u32) -> Vec<[u8; 4]> {
    let pixels = picture.as_slice();
    (y..y + height)
        .flat_map(|row| (x..x + width).map(move |column| (row * picture.width() + column) as usize))
        .map(|i| [pixels[i].r, pixels[i].g, pixels[i].b, pixels[i].a])
        .collect()
}

/// On these pages, the first row follows the pointer. The next rows hold the
/// states normal, hover, pressed, focused, and disabled. The distance between
/// two rows is `step`. The first widget is at x 86.
fn live_row_matches(
    page: Page,
    size: (u32, u32),
    top: u32,
    height: u32,
    step: u32,
    focus_row: bool,
) {
    for look in LOOKS {
        let row = |picture: &Picture, n: u32| part(picture, 84, top + n * step, 70, height);
        let stage = open(page, look, size.0, size.1);
        let (x, y) = (100.0, (top + height / 2) as f32);

        let still = draw(&stage);
        assert_eq!(row(&still, 0), row(&still, 1), "normal, {}", look.name);
        move_to(&stage, x, y);
        let hover = draw(&stage);
        assert_eq!(row(&hover, 0), row(&hover, 2), "hover, {}", look.name);
        press(&stage, x, y);
        let pressed = draw(&stage);
        assert_eq!(row(&pressed, 0), row(&pressed, 3), "pressed, {}", look.name);
        assert_ne!(
            row(&pressed, 0),
            row(&still, 0),
            "pressed has a look, {}",
            look.name
        );
        release(&stage, x, y);
        leave(&stage);
        if focus_row {
            let focused = draw(&stage);
            assert_eq!(row(&focused, 0), row(&focused, 4), "focused, {}", look.name);
        }
    }
}

#[test]
fn a_button_follows_the_pointer() {
    live_row_matches(Page::Button, (440, 210), 12, 23, 31, true);
}

#[test]
fn a_command_button_follows_the_pointer() {
    live_row_matches(Page::CommandButton, (340, 220), 12, 26, 34, false);
}

#[test]
fn a_check_box_changes_with_one_click_and_with_the_space_bar() {
    for look in LOOKS {
        // The first box is clear. The second box of the same row is checked.
        let stage = open(Page::CheckBox, look, 330, 175);
        // The part inside the edge, because the edge also shows the focus.
        let inner = |x: u32| part(&draw(&stage), x + 2, 16, 9, 9);
        let clear = inner(86);
        let checked = inner(143);
        assert_ne!(clear, checked, "{}", look.name);

        click(&stage, 92.0, 20.0);
        leave(&stage);
        assert_eq!(inner(86), checked, "a click sets the mark, {}", look.name);
        click(&stage, 149.0, 20.0);
        leave(&stage);
        assert_eq!(inner(143), clear, "a click removes the mark, {}", look.name);
        key(&stage, " ");
        assert_eq!(
            inner(143),
            checked,
            "the space bar sets the mark, {}",
            look.name
        );
    }
}

#[test]
fn a_disabled_button_ignores_the_pointer() {
    for look in LOOKS {
        let stage = open(Page::Button, look, 440, 210);
        let before = draw(&stage);
        press(&stage, 100.0, 178.0);
        assert_eq!(before.as_bytes(), draw(&stage).as_bytes(), "{}", look.name);
    }
}

#[test]
fn a_combo_box_opens_and_takes_the_value_of_the_row() {
    for look in LOOKS {
        let stage = open(Page::ComboBox, look, 350, 210);
        // The text of the combo boxes: the first follows the pointer.
        let text = |picture: &Picture| part(picture, 92, 16, 60, 15);
        let before = draw(&stage);
        click(&stage, 100.0, 22.0);
        let open_list = draw(&stage);
        assert_ne!(
            before.as_bytes(),
            open_list.as_bytes(),
            "the list opens, {}",
            look.name
        );
        // The first row of the list is below the box.
        click(&stage, 100.0, 45.0);
        leave(&stage);
        let after = draw(&stage);
        assert_ne!(
            text(&before),
            text(&after),
            "the value changes, {}",
            look.name
        );
        assert_eq!(
            part(&before, 84, 70, 200, 130),
            part(&after, 84, 70, 200, 130),
            "the list closes, {}",
            look.name
        );
    }
}

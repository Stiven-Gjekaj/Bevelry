//! Uses the widgets with a pointer and a keyboard, and looks at the result.
//! The screenshot tests hold a widget in a state. These tests show that the
//! pointer and the keyboard bring the widget to the same state.

mod stage;

use bevelry_gallery::{Page, Theme, ThemeName};
use slint::platform::{Key, PointerEventButton, WindowEvent};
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

#[test]
fn a_text_field_takes_the_text_that_the_person_types() {
    for look in LOOKS {
        let stage = open(Page::TextField, look, 410, 235);
        let text = |picture: &Picture| part(picture, 90, 16, 100, 15);
        let before = draw(&stage);
        click(&stage, 180.0, 23.0);
        key(&stage, "x");
        let after = draw(&stage);
        assert_ne!(text(&before), text(&after), "{}", look.name);
        // The last row is read only.
        let read_only = |picture: &Picture| part(picture, 90, 202, 60, 15);
        click(&stage, 180.0, 209.0);
        key(&stage, Key::Home);
        key(&stage, "x");
        leave(&stage);
        // A click in the first field takes the focus and the cursor away.
        click(&stage, 180.0, 23.0);
        assert_eq!(
            read_only(&before),
            read_only(&draw(&stage)),
            "{}",
            look.name
        );
    }
}

#[test]
fn a_scroll_area_and_its_bar_stay_together() {
    for look in LOOKS {
        // The bar is at the right edge of the area, from y 12 to y 102.
        let bar = |stage: &Stage| part(&draw(stage), 289, 12, 17, 90);
        let lines = |stage: &Stage| part(&draw(stage), 86, 12, 200, 90);
        let new = || open(Page::ScrollArea, look, 320, 185);

        let stage = new();
        let top = (bar(&stage), lines(&stage));
        click(&stage, 298.0, 94.0);
        leave(&stage);
        let down = (bar(&stage), lines(&stage));
        assert_ne!(top.0, down.0, "the thumb moves, {}", look.name);
        assert_ne!(top.1, down.1, "the content moves, {}", look.name);
        click(&stage, 298.0, 20.0);
        leave(&stage);
        assert_eq!(
            top,
            (bar(&stage), lines(&stage)),
            "it comes back, {}",
            look.name
        );

        // The person uses the bar first and the wheel after that. The thumb
        // must still follow the content.
        let position = LogicalPosition::new(150.0, 50.0);
        send(
            &stage,
            WindowEvent::PointerScrolled {
                position,
                delta_x: 0.0,
                delta_y: -500.0,
            },
        );
        leave(&stage);
        assert_ne!(
            top.0,
            bar(&stage),
            "the thumb follows the wheel, {}",
            look.name
        );
    }
}

#[test]
fn the_thumb_stays_under_the_pointer_during_a_drag() {
    for look in LOOKS {
        let picture = |points: &[f32]| {
            let stage = open(Page::ScrollArea, look, 320, 185);
            press(&stage, 298.0, 36.0);
            for y in points {
                move_to(&stage, 298.0, *y);
            }
            release(&stage, 298.0, points[points.len() - 1]);
            leave(&stage);
            part(&draw(&stage), 86, 12, 220, 90)
        };
        // The way to a point does not change the result.
        let direct = picture(&[50.0]);
        let steps = picture(&[38.0, 41.0, 44.0, 47.0, 50.0]);
        let back = picture(&[60.0, 40.0, 50.0]);
        assert_ne!(direct, picture(&[36.0]), "the content moves, {}", look.name);
        assert_eq!(direct, steps, "{}", look.name);
        assert_eq!(direct, back, "{}", look.name);
    }
}

#[test]
fn a_list_moves_with_the_keyboard_and_shows_the_row() {
    for look in LOOKS {
        let stage = open(Page::DetailsList, look, 360, 400);
        // The second list has no selected row at the start.
        let rows = |stage: &Stage| part(&draw(stage), 14, 634 - 427 + 12, 300, 75);
        let start = rows(&stage);
        click(&stage, 60.0, 230.0);
        leave(&stage);
        let first = rows(&stage);
        assert_ne!(start, first, "a click selects, {}", look.name);
        key(&stage, Key::End);
        let last = rows(&stage);
        assert_ne!(first, last, "the last row comes into view, {}", look.name);
        key(&stage, Key::Home);
        assert_eq!(
            first,
            rows(&stage),
            "the first row comes back, {}",
            look.name
        );
    }
}

#[test]
fn a_tab_opens_with_a_click() {
    for look in LOOKS {
        // On this page, bar n shows tab n. A click on the second tab of the
        // first bar must give the picture of the second bar.
        let stage = open(Page::TabBar, look, 345, 110);
        let height = if look.name == "windows-98" { 22 } else { 23 };
        let step = height + 8;
        click(&stage, 104.0, 25.0);
        leave(&stage);
        let picture = draw(&stage);
        // The third tab of the first bar holds the hover state, so it is not
        // in the part.
        assert_eq!(
            part(&picture, 12, 12, 100, height),
            part(&picture, 12, 12 + step, 100, height),
            "{}",
            look.name
        );
    }
}

#[test]
fn an_information_bar_closes() {
    for look in LOOKS {
        let stage = open(Page::InfoBar, look, 385, 120);
        let before = draw(&stage);
        click(&stage, 359.0, 25.0);
        leave(&stage);
        assert_ne!(before.as_bytes(), draw(&stage).as_bytes(), "{}", look.name);
    }
}

#[test]
fn an_application_can_give_its_own_theme() {
    let [aero, _, windows_98] = LOOKS;
    let expected = draw(&open(Page::Button, windows_98, 440, 210));

    // The application starts with a style and changes one value of it.
    let stage = open(Page::Button, windows_98, 440, 210);
    let theme = stage.global::<Theme<'_>>();
    let mut style = theme.get_style();
    theme.set_name(ThemeName::Custom);
    let default = draw(&stage);
    assert_eq!(
        default.as_bytes(),
        draw(&open(Page::Button, aero, 440, 210)).as_bytes(),
        "the custom theme starts as Aero"
    );
    theme.set_custom(style.clone());
    assert_eq!(expected.as_bytes(), draw(&stage).as_bytes());

    style.button.push.normal.face = slint::Color::from_rgb_u8(200, 0, 0).into();
    theme.set_custom(style);
    let picture = draw(&stage);
    assert_eq!(part(&picture, 92, 16, 1, 1), [[200, 0, 0, 255]]);
}

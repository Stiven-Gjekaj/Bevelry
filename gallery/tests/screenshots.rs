//! Compares a picture of each widget with the picture in `tests/pictures`.
//! There is one test for each widget, and it draws the page of that widget in
//! each theme. One pixel that changes fails the test.
//!
//! To accept new pictures, look at them first, then run:
//!
//! ```text
//! BEVELRY_ACCEPT=1 cargo test --test screenshots
//! ```

mod stage;

use std::fs;
use std::path::{Path, PathBuf};

use bevelry_gallery::Page;
use slint::{Rgba8Pixel, SharedPixelBuffer};
use stage::{LOOKS, Picture, draw, open};

/// Makes one test for each widget, and the list of the names for the test
/// that looks for a widget with no test.
macro_rules! pages {
    ($($test:ident $widget:literal $page:ident $width:literal x $height:literal)*) => {
        $(#[test]
        fn $test() {
            check(stringify!($test), Page::$page, $width, $height);
        })*

        const TESTED: &[&str] = &[$($widget),*];
    };
}

pages! {
    window_frame "WindowFrame" WindowFrame 500 x 390
    button "Button" Button 440 x 210
    command_button "CommandButton" CommandButton 340 x 220
    check_box "CheckBox" CheckBox 330 x 175
    combo_box "ComboBox" ComboBox 350 x 210
    drop_down_list "DropDownList" DropDownList 240 x 210
    text_field "TextField" TextField 410 x 235
    text_area "TextArea" TextArea 410 x 455
    scroll_bar "ScrollBar" ScrollBar 480 x 230
    scroll_area "ScrollArea" ScrollArea 320 x 185
    details_list "DetailsList" DetailsList 360 x 400
    tab_bar "TabBar" TabBar 345 x 110
    tab_panel "TabPanel" TabPanel 300 x 140
    command_bar "CommandBar" CommandBar 385 x 60
    status_bar "StatusBar" StatusBar 385 x 110
    info_bar "InfoBar" InfoBar 385 x 120
    field_label "FieldLabel" FieldLabel 260 x 75
    heading "Heading" Heading 200 x 75
}

/// Looks for a widget that the library exports and that has no picture. The
/// index also exports structs, enums, and globals. A widget is a name that a
/// component in `ui/` has.
#[test]
fn each_widget_has_a_picture() {
    let ui = bevelry_ui();
    let mut source = String::new();
    for entry in fs::read_dir(&ui).expect("the ui directory opens") {
        let path = entry.expect("the entry opens").path();
        if path.extension().is_some_and(|e| e == "slint") {
            source += &fs::read_to_string(path).expect("the file opens");
        }
    }
    let index = fs::read_to_string(ui.join("index.slint")).expect("the index opens");
    let missing: Vec<&str> = index
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| line.split(|c: char| !c.is_alphanumeric()))
        .filter(|name| is_component(&source, name) && !TESTED.contains(name))
        .collect();
    assert!(missing.is_empty(), "no screenshot test for {missing:?}");
    for name in TESTED {
        assert!(is_component(&source, name), "{name} is not a widget");
    }
}

fn is_component(source: &str, name: &str) -> bool {
    let mut words = source.split_whitespace();
    while let Some(word) = words.next() {
        if word == "component" && words.next() == Some(name) {
            return true;
        }
    }
    false
}

fn bevelry_ui() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui")
}

fn check(name: &str, page: Page, width: u32, height: u32) {
    let accept = std::env::var_os("BEVELRY_ACCEPT").is_some_and(|v| v == "1");
    let pictures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pictures");
    let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pictures");
    let mut faults = Vec::new();

    for look in LOOKS {
        let actual = draw(&open(page, look, width, height));
        let file = format!("{name}.{}.png", look.name);
        let expected_path = pictures.join(&file);
        if accept {
            write(&expected_path, &actual);
            continue;
        }
        let fault = match read(&expected_path) {
            None => "there is no picture to compare with".to_string(),
            Some(expected) => match difference(&expected, &actual) {
                None => continue,
                Some(fault) => fault,
            },
        };
        let actual_path = output.join(&file);
        write(&actual_path, &actual);
        faults.push(format!(
            "{file}: {fault}\n  expected: {}\n  actual:   {}",
            expected_path.display(),
            actual_path.display()
        ));
    }
    assert!(faults.is_empty(), "\n{}", faults.join("\n"));
}

/// Tells how two pictures differ, or gives `None` when they are equal.
fn difference(expected: &Picture, actual: &Picture) -> Option<String> {
    let size = |p: &Picture| (p.width(), p.height());
    if size(expected) != size(actual) {
        return Some(format!(
            "the size is {:?} and not {:?}",
            size(actual),
            size(expected)
        ));
    }
    let changed: Vec<usize> = expected
        .as_slice()
        .iter()
        .zip(actual.as_slice())
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| i)
        .collect();
    let first = *changed.first()?;
    let width = expected.width() as usize;
    Some(format!(
        "{} pixels changed, the first at x {} y {}",
        changed.len(),
        first % width,
        first / width
    ))
}

#[test]
fn one_changed_pixel_is_a_difference() {
    let before = Picture::new(4, 3);
    let mut after = before.clone();
    assert_eq!(difference(&before, &after), None);
    after.make_mut_slice()[6].r = 1;
    assert_eq!(
        difference(&before, &after).as_deref(),
        Some("1 pixels changed, the first at x 2 y 1")
    );
    assert!(difference(&before, &Picture::new(3, 4)).is_some());
}

fn write(path: &Path, picture: &Picture) {
    fs::create_dir_all(path.parent().expect("the path has a directory"))
        .expect("the directory opens");
    let file = fs::File::create(path).expect("the picture opens");
    let mut encoder = png::Encoder::new(file, picture.width(), picture.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header is correct");
    writer
        .write_image_data(picture.as_bytes())
        .expect("the picture is written");
}

fn read(path: &Path) -> Option<Picture> {
    let file = fs::File::open(path).ok()?;
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .expect("the picture is a PNG file");
    let mut bytes = vec![0; reader.output_buffer_size().expect("the picture has a size")];
    let info = reader
        .next_frame(&mut bytes)
        .expect("the picture is complete");
    assert_eq!(info.color_type, png::ColorType::Rgba, "{}", path.display());
    Some(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
        &bytes,
        info.width,
        info.height,
    ))
}

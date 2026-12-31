<div align="center">
  <a href="README.md"><img src="assets/logo.svg" alt="Bevelry" height="44"></a>
</div>

# Contributing to Bevelry

Read the [rules of the ZeroWarnings organization](https://github.com/ZeroWarnings/.github/blob/main/CONTRIBUTING.md) first.
They apply to this repository too.

Read this page before you add a widget or a theme. Open an issue first if the
change is large.

## Set up

You need `rustup`. It installs the compiler that `rust-toolchain.toml` names.

```bash
cargo run -p bevelry-gallery
```

```bash
cargo test
```

On Linux, Slint needs the development files of fontconfig and xkbcommon.

## Where things are

| Path | What it holds |
| ---- | ------------- |
| `ui/index.slint` | Each name that an application can import |
| `ui/style.slint` | The shape of a theme |
| `ui/themes/` | One file for each theme |
| `ui/theme.slint` | The global that selects the theme |
| `ui/surface.slint` | The parts that the widgets draw themselves with |
| `ui/*.slint` | The widgets |
| `gallery/ui/pages/` | One page for each widget |
| `gallery/tests/screenshots.rs` | One screenshot test for each widget |
| `gallery/tests/behavior.rs` | Tests with a pointer and a keyboard |

## Rules

- Draw all art again. Do not copy an icon, a font, a picture, or a list of
  colors from Microsoft or from a different project.
- A widget holds no color. It reads each color from `Theme`.
- A theme changes only values. If a theme needs a new shape, add a value to
  `ui/style.slint` and give it to each theme.
- Write in short sentences, in the present tense.
- Put one change in one commit. Put the code and its tests in the same commit.

## The screenshot tests

A test draws the page of a widget in each theme, without a screen. It compares
the result with the picture in `gallery/tests/pictures`. One pixel that changes
fails the test. The message gives the path of the new picture.

If the change is correct, look at the new pictures and accept them:

```bash
BEVELRY_ACCEPT=1 cargo test -p bevelry-gallery --test screenshots
```

The pictures come from the software renderer of Slint 1.18.1 on macOS. Linux and
Windows give the same pixels, and the CI compares them on all three. A different version of Slint can change them. Put new pictures for a new version
in a commit of their own.

The software renderer does not round the corners of a gradient. Some pictures
therefore show color outside a round corner. The renderer that a desktop
application uses by default draws these corners correctly.

## Add a widget

This example adds `LinkLabel`, a text that the person can click.

### 1. Write the widget

Make `ui/link.slint`:

```slint
// A text that the person can click, like a link on a page.

import { WidgetState } from "style.slint";
import { Theme } from "theme.slint";
import { Label, Looks } from "surface.slint";

export component LinkLabel inherits Rectangle {
    in property <string> text;
    in property <bool> enabled: true;
    // Holds the link in one state, for a gallery or a test.
    in property <WidgetState> show-state;
    callback clicked();

    property <WidgetState> state: Looks.resolve(root.show-state, root.enabled, touch.pressed, touch.has-hover, false);
    property <color> ink: root.state == WidgetState.disabled ? Theme.text.muted : Theme.text.link;

    accessible-role: button;
    accessible-label: root.text;
    accessible-enabled: root.enabled;
    accessible-action-default => {
        if root.enabled { root.clicked(); }
    }

    height: 18px;
    min-width: label.preferred-width;

    label := Label {
        width: parent.width;
        height: parent.height;
        text: root.text;
        ink: root.ink;
        disabled: root.state == WidgetState.disabled;
    }
    // The line below the text shows when the pointer is on the link.
    if root.state == WidgetState.hover || root.state == WidgetState.pressed: Rectangle {
        y: parent.height - 2px;
        height: 1px;
        background: root.ink;
    }

    touch := TouchArea {
        enabled: root.enabled;
        mouse-cursor: pointer;
        clicked => { root.clicked(); }
    }
}
```

`Looks.resolve` gives the state of the widget. `show-state` holds one state, so
the gallery can show each state at the same time. A widget with a box draws it
with `Surface { look: Looks.pick(<style>, root.state); }`.

### 2. Export it

Add this line to `ui/index.slint`:

```slint
export { LinkLabel } from "link.slint";
```

### 3. Write its page

Make `gallery/ui/pages/link-label.slint`:

```slint
import { LinkLabel, WidgetState } from "@bevelry";
import { Line, Sample, Sheet } from "base.slint";

export component LinkLabelPage inherits Sheet {
    for shown in Sample.states: Line {
        name: shown.name;
        LinkLabel { text: "A link"; show-state: shown.state; enabled: shown.state != WidgetState.disabled; }
    }
}
```

Add three lines to `gallery/ui/pages.slint`, next to the lines that look the
same:

```slint
import { LinkLabelPage } from "pages/link-label.slint";
```

```slint
    link-label,
```

```slint
        if root.page == Page.link-label: LinkLabelPage { }
```

Add one line to the end of each list in `gallery/ui/gallery.slint`. `widgets`
has the name, and `pages` has the page:

```slint
        { cells: [{ text: "LinkLabel" }] },
```

```slint
        Page.link-label,
```

### 4. Add its screenshot test

Add one line to the `pages!` list in `gallery/tests/screenshots.rs`. It has the
name of the test, the name of the widget, the page, and the size of the
picture:

```rust
    link_label "LinkLabel" LinkLabel 160 x 175
```

`cargo test` fails when `ui/index.slint` exports a widget and this list does
not have it.

### 5. Look at it

Accept the new pictures with the command above. Then open the three
`link_label` pictures in `gallery/tests/pictures`, and look at each one. A test
only knows that a picture changed. It does not know that a picture is correct.

If the widget does something, add a test to `gallery/tests/behavior.rs`.

## Add a theme

This example adds Teal, a flat theme with one line around each box.

### 1. Write the theme

Make `ui/themes/teal.slint`. Give a value to each field. A field that you do
not write gets zero or the transparent color, and the compiler does not tell
you.

```slint
// The Teal theme: flat boxes with one line.

import { ControlStyle, SurfaceStyle, ThemeStyle } from "../style.slint";

export global Teal {
    // A flat box with one line around it.
    pure function box(face: brush, text: color, line: color) -> SurfaceStyle {
        { face: face, text: text, outer-light: line, outer-dark: line, inner-light: transparent, inner-dark: transparent, radius: 0px }
    }

    property <ControlStyle> push: {
        normal: box(#d5ebe8, #0b2b28, #2d7d74),
        hover: box(#bfe2dd, #0b2b28, #1c5f57),
        pressed: box(#2d7d74, #ffffff, #1c5f57),
        focused: box(#d5ebe8, #0b2b28, #1c5f57),
        disabled: box(#e6efee, #8fa5a2, #b5c7c5),
    };
    property <ControlStyle> strong: {
        normal: box(#2d7d74, #ffffff, #1c5f57),
        hover: box(#36958a, #ffffff, #1c5f57),
        pressed: box(#1c5f57, #ffffff, #0b2b28),
        focused: box(#2d7d74, #ffffff, #0b2b28),
        disabled: box(#e6efee, #8fa5a2, #b5c7c5),
    };
    property <ControlStyle> quiet: {
        normal: box(transparent, #0b2b28, transparent),
        hover: box(#bfe2dd, #0b2b28, transparent),
        pressed: box(#2d7d74, #ffffff, transparent),
        focused: box(transparent, #0b2b28, transparent),
        disabled: box(transparent, #8fa5a2, transparent),
    };
    property <ControlStyle> field: {
        normal: box(#ffffff, #0b2b28, #7fb0aa),
        hover: box(#ffffff, #0b2b28, #2d7d74),
        pressed: box(#ffffff, #0b2b28, #1c5f57),
        focused: box(#ffffff, #0b2b28, #1c5f57),
        disabled: box(#e6efee, #8fa5a2, #b5c7c5),
    };
    property <SurfaceStyle> chosen: box(#2d7d74, #ffffff, transparent);

    out property <ThemeStyle> style: {
        face: #eef6f5,
        content: #ffffff,
        text: {
            size: 12px, heading-size: 16px, body: #0b2b28, heading: #1c5f57,
            muted: #5b7a76, link: #1c5f57, placeholder: #8fa5a2,
            placeholder-italic: false, disabled-shadow: transparent,
            selection: #2d7d74, selection-text: #ffffff,
        },
        focus: { ring: #0b2b28, dotted: true },
        button: { height: 24px, min-width: 75px, press-offset: 0px, push: push, primary: strong, command: quiet },
        check: { square: field },
        field: { height: 24px, field: field, combo: field, combo-button: quiet, combo-button-width: 18px },
        popup: { surface: box(#ffffff, #0b2b28, #2d7d74), row-selected: chosen, row-height: 20px, shadow: transparent },
        scroll: { width: 15px, track: #e0eeec, track-dots: transparent, arrow: quiet, thumb: push, grip: transparent },
        list: {
            surface: box(#ffffff, #0b2b28, #7fb0aa), header: quiet, header-height: 22px,
            sort-arrow: #2d7d74, sort-arrow-after-title: true, row-height: 20px,
            row-hover: box(#e0eeec, #0b2b28, transparent), row-selected: chosen, row-inset: 0px,
        },
        frame: {
            active: box(#2d7d74, #0b2b28, #0b2b28), inactive: box(#9dbdb9, #0b2b28, #5b7a76),
            edge: 4px, title-top: 2px, title-height: 24px,
            title: box(transparent, #ffffff, transparent), title-inactive: box(transparent, #e6efee, transparent),
            title-weight: 600, client: box(#eef6f5, #0b2b28, transparent),
            caption: strong, close: strong, caption-width: 22px, close-width: 22px, caption-height: 18px,
            caption-top: 2px, caption-right: 0px, caption-gap: 2px, close-gap: 2px, caption-joined: false,
            glyph-shadow: transparent, shine: transparent,
        },
        bar: {
            command: box(#d5ebe8, #0b2b28, transparent), command-line: #7fb0aa,
            status: box(#d5ebe8, #0b2b28, transparent), status-line: #7fb0aa,
            status-pane: box(transparent, #0b2b28, transparent),
            info: box(#fff6d6, #0b2b28, #c9b458), info-line: transparent, info-mark: #f0c419, info-mark-line: #0b2b28,
        },
        tab: { height: 24px, drop: 2px, line: 1px, tab: push, selected: box(#ffffff, #0b2b28, #2d7d74), panel: box(#ffffff, #0b2b28, #2d7d74) },
    };
}
```

The comments in `ui/style.slint` tell what each field does.
`ui/themes/windows-98.slint` shows how to draw a box with a light edge and a
dark edge.

### 2. Let an application select it

Change `ui/theme.slint` in three places. Import the theme:

```slint
import { Teal } from "themes/teal.slint";
```

Add its name to the enum:

```slint
export enum ThemeName { aero, windows-98, teal, custom }
```

Add a line to `style`, below the line of `custom`:

```slint
        : root.name == ThemeName.teal ? Teal.style
```

### 3. Show it in the gallery

Add the theme to the two lists in `gallery/ui/gallery.slint`:

```slint
    property <[ThemeName]> themes: [ThemeName.aero, ThemeName.windows-98, ThemeName.teal];
    property <[string]> theme-names: ["Aero", "Windows 98", "Teal"];
```

### 4. Add it to the tests

Change `LOOKS` in `gallery/tests/stage/mod.rs`. Change the number of the looks
to 4, and add the look:

```rust
    Look {
        name: "teal",
        theme: ThemeName::Teal,
        dark: false,
    },
```

`cargo test` now fails, because the new theme has no pictures. Accept them with
the command above, and look at each picture with `teal` in its name.

The tests in `behavior.rs` have positions in pixels. A theme with a different
height of a button or a row can need `LOOKS` without the new theme there.

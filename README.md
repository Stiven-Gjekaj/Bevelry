# Bevelry

Retro desktop widgets for [Slint](https://slint.dev) applications. There are
18 widgets and two themes, Aero and Windows 98. Each widget has the same name
in each theme, and an application can change the theme while it runs.

| Aero | Windows 98 |
| ---- | ---------- |
| ![The gallery in the Aero theme](docs/aero.png) | ![The gallery in the Windows 98 theme](docs/windows-98.png) |

## Use it in an application

Bevelry needs Slint 1.18.1. It is not on crates.io, so give Cargo the path of
a clone:

```toml
[dependencies]
slint = "=1.18.1"

[build-dependencies]
bevelry = { path = "../Bevelry" }
slint-build = "=1.18.1"
```

Tell the Slint compiler where the library is, in `build.rs`:

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(bevelry::library_paths());
    slint_build::compile_with_config("ui/main.slint", config).unwrap();
}
```

Import the widgets in `ui/main.slint`:

```slint
import { Button, CheckBox, Theme, ThemeName } from "@bevelry";

export component Main inherits Window {
    background: Theme.face;
    VerticalLayout {
        padding: 12px;
        spacing: 8px;
        CheckBox {
            text: "Windows 98";
            toggled(on) => { Theme.name = on ? ThemeName.windows-98 : ThemeName.aero; }
        }
        Button { text: "OK"; primary: true; }
    }
}
```

An application in C++, Python, or JavaScript gives the compiler the library
path `bevelry=<clone>/ui/index.slint`.

## The widgets

| Widget | What it is |
| ------ | ---------- |
| `WindowFrame` | The border, the title bar, and the caption buttons of a window |
| `Button`, `CommandButton` | A push button, and a flat button for a command bar |
| `CheckBox` | A box with a mark and a text |
| `ComboBox`, `DropDownList` | A box that opens a list, and the list alone |
| `TextField`, `TextArea` | A text with one line, and a text with many lines |
| `ScrollBar`, `ScrollArea` | A vertical scroll bar, and an area with one |
| `DetailsList` | Rows and columns, with headers that sort |
| `TabBar`, `TabPanel` | A row of tabs, and the panel below it |
| `CommandBar`, `StatusBar`, `InfoBar` | The bars of a window |
| `FieldLabel`, `Heading` | Text in the colors of the theme |

`DetailsList` takes general columns and rows:

```slint
DetailsList {
    columns: [
        { title: "Name", width: 120px },
        { title: "Size", width: 60px, align: TextHorizontalAlignment.right },
    ];
    rows: [
        { cells: [{ text: "Notes", bold: true }, { text: "12" }] },
        { cells: [{ text: "Letters" }, { text: "7", color: #c03020 }], muted: true },
    ];
    sort(column) => { /* The application sorts the rows. */ }
}
```

A cell can also hold an icon and colored tags. The person changes the width of
a column with a drag, and the list writes it to `columns`.

## The themes

`Theme` is a global. An application sets these properties:

| Property | What it does |
| -------- | ------------ |
| `name` | `ThemeName.aero`, `ThemeName.windows-98`, or `ThemeName.custom` |
| `dark` | Selects the dark form of Aero. Windows 98 has no dark form |
| `font-family` | The font of all text. The empty text selects the font of the system |
| `custom` | The `ThemeStyle` that `ThemeName.custom` selects |

Bevelry has no font in it. The gallery uses Open Sans.

`Theme` holds only what the widgets need. Keep the colors of an application in
a global of the application.

## The gallery

The gallery shows each widget in each state and theme:

```bash
cargo run -p bevelry-gallery
```

## Change it

[CONTRIBUTING.md](CONTRIBUTING.md) shows how to add a widget or a theme.
[docs/hotdogstand.md](docs/hotdogstand.md) shows how to move HotDogStand to
this library.

## License

Bevelry is under the [MIT license](LICENSE). The Open Sans font in
`gallery/ui/fonts` is under the
[SIL Open Font License](gallery/ui/fonts/OFL.txt). It is not in the library
crate.

The widgets come from HotDogStand, by the same author. All art is drawn for
this project. No icon, font, or picture of Microsoft is in it. Windows and Aero
are names of Microsoft, and this project has no connection with Microsoft.

<div align="center">

![Bevelry](assets/banner.svg)

### Retro desktop widgets for Slint

_Glass or gray, with the same code_

![Rust](https://img.shields.io/badge/rust-134650?style=for-the-badge&logo=rust&logoColor=fff8e0)
![Slint](https://img.shields.io/badge/slint_1.18.1-2a7f8e?style=for-the-badge&logoColor=fff8e0)
![Widgets](https://img.shields.io/badge/18_widgets-4a9fae?style=for-the-badge&logoColor=fff8e0)
![Themes](https://img.shields.io/badge/2_themes-e9d8a6?style=for-the-badge&logoColor=134650)
[![MIT licence](https://img.shields.io/badge/mit_licence-fff8e0?style=for-the-badge&logoColor=134650)](LICENSE)

<p align="center">
  <a href="#overview"><b>Overview</b></a> |
  <a href="#features"><b>Features</b></a> |
  <a href="#screenshots"><b>Screenshots</b></a> |
  <a href="#quick-start"><b>Quick Start</b></a> |
  <a href="#the-widgets"><b>Widgets</b></a> |
  <a href="#the-themes"><b>Themes</b></a> |
  <a href="#documentation"><b>Documentation</b></a> |
  <a href="CONTRIBUTING.md"><b>Contributing</b></a>
</p>

</div>

---

> [!NOTE]
> **Bevelry is new.** All 18 widgets work in each theme, and each one has
> screenshot tests. The tests pass on Linux, macOS, and Windows. Nobody has used
> the gallery on a Linux or a Windows desktop yet. Bevelry is not on crates.io.
> See [CHANGELOG.md](CHANGELOG.md).

---

## Overview

**Bevelry** gives a [Slint](https://slint.dev) application the look of an old
desktop. It has 18 widgets and two themes, Aero and Windows 98. A widget has
the same name and the same properties in each theme. An application can change
the theme while it runs.

The name comes from the bevel, the light edge and the dark edge that make a
flat box look like a button.

The widgets come from
[HotDogStand](https://github.com/Stiven-Gjekaj/HotDogStand), a ticket manager
by the same author.

## Features

<table>
<tr>
<td width="50%" valign="top">

**Widgets**

- Buttons, check boxes, and combo boxes
- Text fields with one line or many lines
- A list with columns, a sort, icons, and tags
- Tabs, scroll areas, and three kinds of bar
- A window frame with its own title bar

</td>
<td width="50%" valign="top">

**Themes**

- Aero, with a light form and a dark form
- Windows 98
- A theme of your own, as one value
- A change of theme while the application runs
- No color in a widget

</td>
</tr>
<tr>
<td width="50%" valign="top">

**For the person**

- Buttons, check boxes, combo boxes, text fields, and lists work with the
  keyboard
- Each control except the scroll bar gives its role to a screen reader
- A disabled control looks disabled

</td>
<td width="50%" valign="top">

**For the developer**

- Plain `.slint` files with no code to run
- A gallery with each widget in each state
- Screenshot tests that find one changed pixel
- A guide to add a widget or a theme

</td>
</tr>
</table>

## Screenshots

<p align="center">
  <img src="assets/screenshots/aero.png" alt="The gallery in the Aero theme" width="49%">
  <img src="assets/screenshots/windows-98.png" alt="The gallery in the Windows 98 theme" width="49%">
</p>

The gallery, in Aero and in Windows 98.

## Quick Start

### Look at the gallery

You need [rustup](https://rustup.rs). On Linux, Slint also needs the
development files of fontconfig and xkbcommon.

```bash
git clone https://github.com/Stiven-Gjekaj/Bevelry.git
```

```bash
cd Bevelry && cargo run -p bevelry-gallery
```

### Use it in an application

Bevelry needs Slint 1.18.1. Give Cargo the repository and the tag:

```toml
[dependencies]
slint = "=1.18.1"

[build-dependencies]
bevelry = { git = "https://github.com/Stiven-Gjekaj/Bevelry", tag = "v1" }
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

[docs/widgets.md](docs/widgets.md) lists each property and each callback.

## The themes

`Theme` is a global. An application sets these properties:

| Property | What it does |
| -------- | ------------ |
| `name` | `ThemeName.aero`, `ThemeName.windows-98`, or `ThemeName.custom` |
| `dark` | Selects the dark form of Aero. Windows 98 has no dark form |
| `font-family` | The font of all text. The empty text selects the font of the system |
| `custom` | The `ThemeStyle` that `ThemeName.custom` selects |

Bevelry has no font in it. The gallery uses Open Sans.
[docs/themes.md](docs/themes.md) shows how to give a theme of your own.

## Documentation

| Document | What it holds |
| -------- | ------------- |
| [docs/widgets.md](docs/widgets.md) | The properties, the callbacks, and an example of each widget |
| [docs/themes.md](docs/themes.md) | How a theme works, and how to give your own |
| [docs/architecture.md](docs/architecture.md) | The parts of the project, and the reason for each one |
| [docs/hotdogstand.md](docs/hotdogstand.md) | How to move HotDogStand to this library |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to add a widget or a theme, with full examples |
| [CHANGELOG.md](CHANGELOG.md) | What each version changes, and the version rule |
| [SUPPORT.md](SUPPORT.md) | Where to ask a question |
| [SECURITY.md](SECURITY.md) | How to report a security problem |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | How we treat each other |
| [TERMS.md](TERMS.md) | The terms of use |
| [AGENTS.md](AGENTS.md) | The rules for an agent that works here |

## Not affiliated with Microsoft

This project has no connection with Microsoft. Windows and Aero are names of
Microsoft. All art is drawn for this project. No icon, font, or picture of
Microsoft is in it.

## License

Bevelry is under the [MIT license](LICENSE). The Open Sans font in
`gallery/ui/fonts` is under the
[SIL Open Font License](gallery/ui/fonts/OFL.txt). It is not in the library
crate.

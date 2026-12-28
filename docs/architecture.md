<div align="center">
  <a href="../README.md"><img src="../assets/logo.svg" alt="Bevelry" height="44"></a>
</div>

# Architecture

This page tells what the parts of Bevelry are and why they are that way.

## The parts

```
ui/                the library: each widget, and the themes
  index.slint      each name that an application can import
  style.slint      the shape of a theme
  theme.slint      the global that selects the theme
  themes/          one file for each theme
  surface.slint    the parts that the widgets draw themselves with
src/lib.rs         the crate: it gives the path of ui/index.slint
gallery/           an application that shows each widget
  ui/pages/        one page for each widget
  tests/           the screenshot tests and the behavior tests
```

## The library is source, not a binary

A Slint component library is a set of `.slint` files. The compiler of the
application reads them through a library path. The name before the path is the
name in the import: `@bevelry`.

The crate has almost no code. `bevelry::library_paths()` gives the map that
`CompilerConfiguration::with_library_paths` takes. The crate has no
dependencies, so it is a build dependency and adds nothing to the program.

A language that is not Rust uses the same files. It gives the compiler the
path `bevelry=<clone>/ui/index.slint`.

## A theme is one value

`ThemeStyle` is a struct. It holds each color, each size, and each choice of
one theme. A theme file gives one value of it.

- A widget has one form for all themes. It has no `if` for the name of a theme.
- An application can make its own theme and does not change the library.
- A change of theme is one change of a property, so it works while the
  application runs.

The `Theme` global gives the parts of the value, such as `Theme.button`. A
widget reads only the part that it needs.

## One box draws both themes

`SurfaceStyle` is a face and two lines around it. Each line has a light color
and a dark color. When the two colors are different, the line is a bevel, as
in Windows 98. When they are equal, the line goes around the box with round
corners, as in Aero. `Surface` in `ui/surface.slint` draws this box, and each
widget uses it.

## A state that can hold still

A widget has the states normal, hover, pressed, focused, and disabled. The
pointer and the keyboard select one. `show-state` holds a widget in one state,
so that the gallery can show all of them at the same time. A test can then draw
a pressed button without a pointer. An application does not need it.

## The tests

- `gallery/tests/screenshots.rs` draws the page of each widget in Aero, in the
  dark form of Aero, and in Windows 98. It uses the software renderer of Slint,
  which needs no screen. It compares each pixel with an accepted picture.
- `gallery/tests/behavior.rs` uses the widgets with a pointer and a keyboard.
- The screenshot tests fail when `ui/index.slint` exports a widget that has no
  picture.

A picture belongs to one version of Slint. This is one reason why the project
pins Slint. The accepted pictures come from macOS, and Linux and Windows give the
same pixels.

`.github/workflows/ci.yml` runs the format check, the lints, and all tests on the
three systems for each push to `main` and for each pull request. When a picture
changes, the run keeps the new one as an artifact.

## The Slint version

`Cargo.toml` pins Slint 1.18.1, the version that HotDogStand uses. The two
projects change it together.

## The version

The version is a date. [CHANGELOG.md](../CHANGELOG.md) holds the rule.

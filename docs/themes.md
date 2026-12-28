<div align="center">
  <a href="../README.md"><img src="../assets/logo.svg" alt="Bevelry" height="44"></a>
</div>

# Themes

A theme changes how the widgets look. It does not change what they do.

## Select a theme

`Theme` is a global. Set its properties from `.slint` code:

```slint
import { Button, Theme, ThemeName } from "@bevelry";

export component Main inherits Window {
    background: Theme.face;
    init => {
        Theme.name = ThemeName.aero;
        Theme.dark = true;
        Theme.font-family = "Open Sans";
    }
    Button { text: "OK"; }
}
```

| Property | What it does |
| -------- | ------------ |
| `name` | `ThemeName.aero`, `ThemeName.windows-98`, or `ThemeName.custom` |
| `dark` | Selects the dark form of Aero. Windows 98 has no dark form |
| `font-family` | The font of all text. The empty text selects the font of the system |
| `custom` | The `ThemeStyle` that `ThemeName.custom` selects |

Bevelry does not read the dark mode of the system. The application decides.

To set a property from Rust, export the global from your main file. Then use
`app.global::<Theme>()`:

```slint
export { Theme, ThemeName } from "@bevelry";
```

## Read a color of the theme

Your own parts can use the colors of the theme:

```slint
import { Theme } from "@bevelry";

export component Note inherits Rectangle {
    background: Theme.content;
    Text {
        text: "A note";
        color: Theme.text.muted;
        font-family: Theme.font-family;
        font-size: Theme.text.size;
    }
}
```

`Theme` holds only what the widgets need. Keep the colors of your application
in a global of your application.

## Change a part of a theme

`ThemeName.custom` starts as a copy of the light form of Aero. Change the
fields that you want:

```slint
import { Button, Theme, ThemeName } from "@bevelry";

export component Main inherits Window {
    background: Theme.face;
    init => {
        Theme.custom.face = #f4ecd8;
        Theme.custom.text.heading = #7a5c1e;
        Theme.name = ThemeName.custom;
    }
    Button { text: "OK"; }
}
```

## Give a full theme

A full theme is one value of `ThemeStyle`. A field that you do not write gets
zero or the transparent color, and the compiler does not tell you.

[CONTRIBUTING.md](../CONTRIBUTING.md#add-a-theme) has a full example with each
field. `Theme.custom` takes the same value, so the example also works in an
application.

## The parts of a style

| Field | What it holds |
| ----- | ------------- |
| `face`, `content` | The background of a window, and of its content |
| `text` | The sizes and the colors of text, and the selection |
| `focus` | The mark of the keyboard focus |
| `button` | The push button, the primary button, and the command button |
| `check` | The square of a check box |
| `field` | The text fields and the combo box |
| `popup` | The list that a combo box opens |
| `scroll` | The scroll bar |
| `list` | The rows and the headers of a `DetailsList` |
| `frame` | The window frame and its caption buttons |
| `bar` | The command bar, the status bar, and the information bar |
| `tab` | The tabs and their panel |

A box in a style is a `SurfaceStyle`. It has a face, a text color, a radius,
and two lines. The outer line is at the edge. The inner line is one pixel
inside it. The light color goes to the top and the left. The dark color goes to
the bottom and the right. When the two colors of a line are equal, the line
goes around the box with round corners.

A control has five boxes, one for each state. They are in a `ControlStyle`:
`normal`, `hover`, `pressed`, `focused`, and `disabled`.

The comments in [ui/style.slint](../ui/style.slint) tell what each field does.

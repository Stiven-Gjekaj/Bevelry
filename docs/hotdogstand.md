# Move HotDogStand to Bevelry

The widgets come from `crates/hotdogstand/ui/aero` in HotDogStand. This page
lists what is different.

## The names

| HotDogStand | Bevelry |
| ----------- | ------- |
| `aero/index.slint` | `@bevelry` |
| `AeroFrame` | `WindowFrame` |
| `DetailsList.titles` and `widths` | `columns`, a list of `ListColumn` |
| `DetailsList.current` | `current-index` |
| `DetailsList.activate` | `activated` |
| `TicketRow` | `ListRow` |
| `TicketRow.closed` | `ListRow.muted` |
| `TicketRow.labels` and `labels-column` | `ListCell.tags` |
| `priority-level` and `priority-column` | `ListCell.color` and `ListCell.bold` |
| `Theme.text`, `Theme.muted-text` | `Theme.text.body`, `Theme.text.muted` |

`Theme` has groups now. For example, `Theme.row-height` is
`Theme.list.row-height`.

## What stays in the application

These colors are about tickets or about the application. They are not in
Bevelry. Put them in a global of HotDogStand:

- `priority-colors`
- `comment-face` and `comment-border`
- `menu-background`, `menu-border`, `menu-gutter`, and the `menu-hover` colors,
  because the menu of HotDogStand is not one of the Aero widgets
- The colors of the Hot Dog Stand theme. Put them in a `ThemeStyle`, and give
  it to `Theme.custom`

Bevelry has no font. HotDogStand sets `Theme.font-family` to "Open Sans" and
keeps its font files.

## Faults that are corrected here

HotDogStand still has these faults:

- The first click on a `Button`, a `CheckBox`, or a `ComboBox` only takes the
  focus. The person must click again. The `FocusScope` is above the
  `TouchArea`, and it keeps the first press.
- The thumb of a `ScrollArea` does not follow the wheel after the person uses
  the scroll bar. The bar writes its value, and this removes the binding.
- The rows of a `DetailsList` and the text of a `TextArea` go below the scroll
  bar.

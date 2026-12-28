<div align="center">
  <a href="../README.md"><img src="../assets/logo.svg" alt="Bevelry" height="44"></a>
</div>

# Widgets

Each widget comes from `@bevelry`. The direction of a property tells who
writes it: `in` is for the application, `out` is for the widget, and `in-out`
is for both.

Some widgets have `show-state`, `show-hover`, `show-part`, `show-row`,
`show-header`, or `show-caption`. These hold a widget in one state for the
gallery and the tests. An application does not need them, so the tables below
do not list them.

## Button

A push button. Space and Enter press it.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `text` | `in string` | The text on the button |
| `enabled` | `in bool` | False disables it. The default is true |
| `primary` | `in bool` | Marks the default button of a window |
| `clicked()` | callback | The person presses the button |

```slint
Button { text: "Save"; primary: true; clicked => { debug("saved"); } }
```

## CommandButton

A flat button that shows its box when the pointer is on it. Put it in a
`CommandBar`.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `text` | `in string` | The text |
| `icon` | `in image` | A small picture before the text |
| `enabled` | `in bool` | False disables it. The default is true |
| `has-menu` | `in bool` | Draws a small arrow after the text |
| `clicked()` | callback | The person presses the button |

`has-menu` only draws the arrow. The application opens the menu.

```slint
CommandButton { text: "Open"; has-menu: true; }
```

## CheckBox

A box with a mark and a text. Space changes it.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `text` | `in string` | The text after the box |
| `checked` | `in-out bool` | True when the box has a mark |
| `enabled` | `in bool` | False disables it. The default is true |
| `swatch` | `in color` | A small square of color before the text |
| `toggled(bool)` | callback | The person changes the box |

```slint
CheckBox { text: "Red"; swatch: #c03020; checked: true; }
```

## ComboBox

A box that opens a list. The person selects a value and cannot type one. The
Up and Down keys change the value. Space and Enter open the list.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `model` | `in [string]` | The values |
| `current-index` | `in-out int` | The position of the value |
| `enabled` | `in bool` | False disables it. The default is true |
| `selected(int)` | callback | The person selects a value |

```slint
ComboBox { model: ["Low", "Normal", "High"]; current-index: 1; }
```

## DropDownList

The list that a `ComboBox` opens. Use it alone in a `PopupWindow` of your own.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `model` | `in [string]` | The values |
| `current-index` | `in int` | The position of the marked row, or -1 |
| `selected(int)` | callback | The person selects a row |

```slint
DropDownList { model: ["Cut", "Copy", "Paste"]; }
```

## TextField

A text with one line.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `text` | `in-out string` | The text |
| `placeholder` | `in string` | A weak text that shows when the field is empty |
| `enabled` | `in bool` | False disables it. The default is true |
| `read-only` | `in bool` | The person can select the text but not change it |
| `edited(string)` | callback | The person changes the text |
| `accepted(string)` | callback | The person presses Enter |
| `select-all()` | function | Selects the full text |

```slint
TextField { placeholder: "Search"; accepted(text) => { debug(text); } }
```

## TextArea

A text with many lines and a scroll bar.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `text` | `in-out string` | The text |
| `placeholder` | `in string` | A weak text that shows when the field is empty |
| `enabled` | `in bool` | False disables it. The default is true |
| `read-only` | `in bool` | The person can select the text but not change it |
| `edited(string)` | callback | The person changes the text |

```slint
TextArea { placeholder: "Write a comment"; }
```

## ScrollBar

A vertical scroll bar. `ScrollArea` has one, so most applications do not need
this widget.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `value` | `in-out length` | The position of the content, from 0 to `maximum` |
| `maximum` | `in length` | The largest position |
| `page-size` | `in length` | The height of the part in view |
| `step` | `in length` | The distance of one click on an arrow |
| `scrolled(length)` | callback | The person moves the bar |

```slint
ScrollBar { maximum: 400px; page-size: 200px; }
```

## ScrollArea

An area that scrolls up and down. Put the content in it as children.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `content-height` | `in length` | The height of the content |
| `offset` | `out length` | How far the content is scrolled |
| `visible-width` | `out length` | The width that the scroll bar leaves for the content |
| `scroll-to(length)` | function | Scrolls to a position |

Inside the area, `parent.width` is the full width, with the bar. Use
`visible-width` for the content.

```slint
area := ScrollArea {
    content-height: content.preferred-height;
    content := VerticalLayout {
        width: area.visible-width;
        for i in 40: FieldLabel { text: "Line \{i}"; }
    }
}
```

## DetailsList

Rows and columns, like the details view of a file manager. It makes only the
rows that are in view, so a long list stays fast.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `columns` | `in-out [ListColumn]` | The columns. The list writes a width when the person drags the edge of a header |
| `rows` | `in [ListRow]` | The rows |
| `sort-column` | `in int` | The column with the sort arrow, or -1 |
| `sort-descending` | `in bool` | The direction of the arrow |
| `current-index` | `in-out int` | The position of the selected row, or -1 |
| `empty-text` | `in string` | The text of a list with no rows |
| `selected(int)` | callback | The person selects a row |
| `sort(int)` | callback | The person clicks the header of a column |
| `activated(int)` | callback | The person opens a row with a double click or with Enter |
| `show-current()` | function | Scrolls to the selected row |

The list does not sort. The application sorts `rows` and then sets
`sort-column` and `sort-descending`.

| Struct | Fields |
| ------ | ------ |
| `ListColumn` | `title`, `width`, `align` |
| `ListRow` | `cells`, and `muted` for a row in a weak color |
| `ListCell` | `text`, `color`, `bold`, `icon`, `tags`. The transparent color selects the color of the theme |
| `ListTag` | `text`, `color`. A small box with a text, after the text of the cell |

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

## TabBar and TabPanel

A row of tabs, and the panel below it. Put the panel directly below the row,
with the same width and with no space between them.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `tabs` | `in [string]` | The names of the tabs |
| `current-index` | `in-out int` | The position of the selected tab |
| `changed(int)` | callback | The person selects a different tab |

The properties are those of `TabBar`. `TabPanel` takes only children.

```slint
VerticalLayout {
    bar := TabBar { tabs: ["General", "Colors"]; }
    TabPanel {
        if bar.current-index == 0: FieldLabel { text: "The general page"; }
        if bar.current-index == 1: FieldLabel { text: "The colors page"; }
    }
}
```

## CommandBar

A bar at the top of a window. Put `CommandButton` elements in it.

The empty `Rectangle` at the end takes the space that is left, so the buttons
stay at the left.

```slint
CommandBar {
    CommandButton { text: "New"; }
    CommandButton { text: "Delete"; enabled: false; }
    Rectangle { }
}
```

## StatusBar

A bar at the bottom of a window.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `text` | `in string` | The text in the bar |

```slint
StatusBar { text: "3 items"; }
```

## InfoBar

A yellow bar with a message and a button that closes it.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `text` | `in-out string` | The message. A bar with no text has no height |
| `closed()` | callback | The person closes the bar |

The close button sets `text` to the empty text.

```slint
InfoBar { text: "The file is read only."; }
```

## FieldLabel and Heading

Text in the font and the colors of the theme. `FieldLabel` is the name of a
field. `Heading` is the title of a part of a window. Both are `Text` elements
and have all the properties of `Text`.

```slint
Heading { text: "Colors"; }
```

## WindowFrame

The border, the title bar, and the caption buttons of a window. Use it in a
window that has no frame from the system. Put the content in it as children.

| Name | Type | What it does |
| ---- | ---- | ------------ |
| `title` | `in string` | The text in the title bar |
| `icon` | `in image` | The small picture before the title |
| `system-frame` | `in bool` | True when the system draws the frame. Then the widget draws only the inside |
| `maximized` | `in bool` | Draws the restore button in place of the maximize button |
| `active` | `in bool` | False draws the frame of a window that is not in front. The default is true |
| `resizable` | `in bool` | False removes the edges that resize, and the maximize button. The default is true |
| `can-minimize` | `in bool` | False removes the minimize button. The default is true |
| `minimize()` | callback | The person clicks the minimize button |
| `toggle-maximize()` | callback | The person clicks the maximize button, or clicks the title bar two times |
| `close()` | callback | The person clicks the close button |
| `start-resize(ResizeEdge)` | callback | The person drags an edge or a corner |

The frame moves the window when the person drags the title bar. The application
must resize the window. [gallery/src/main.rs](../gallery/src/main.rs) shows how
to do this with winit.

```slint
export component Main inherits Window {
    no-frame: true;
    preferred-width: 480px;
    preferred-height: 320px;
    callback start-resize(ResizeEdge);
    WindowFrame {
        width: 100%;
        height: 100%;
        title: "Notes";
        close => { root.hide(); }
        start-resize(edge) => { root.start-resize(edge); }
        VerticalLayout {
            Rectangle { }
            StatusBar { text: "Ready"; }
        }
    }
}
```

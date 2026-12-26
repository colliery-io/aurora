# Changelog

## Unreleased

AURORA-T-0019. Nothing is removed or renamed, and no size changes.

- The button, the input, the pill, the chip, the panel, the card, the nav
  link, the table, the tabs, the menu, the page header, the modal and the
  app shell take their padding, their gap and their font size from tokens:
  `--pad-*`, `--gap-*` and new `--fs-*` names. Each default is the size of
  before. A product sets a token in a `:root` rule after the Aurora
  stylesheet to change its density. The token reference lists each name.

## 0.7.2

AURORA-T-0018. Nothing is removed or renamed.

- `provide_theme` reads a stored "hyper" again after mount. Called before
  `<AuroraStyles hyper=true/>` mounted the hyper stylesheet, it read the
  choice as System: `ThemeToggle` marked System while the page showed
  hyper. Only a System choice changes, so a choice made since stays.

## 0.7.1

AURORA-T-0017. Nothing is removed or renamed.

- The skipped status hue (`--skip`, `--skip-fg`) is orange, not pink: the
  pink read as failed. Light `#b84a00` / `#a04000`, dark `#ff8f4a`, hyper
  `#ff8a1f`. It sits between cancelled (gold) and failed (red); the contrast
  checks pass in each theme.

## 0.7.0

AURORA-T-0016. Nothing is removed or renamed. `LayoutOptions` has a new
public field, so code that builds it with a struct literal must add
`lane_rows` or use `..Default::default()`.

- `graph_layout`: `LayoutOptions::lane_rows` (default `false`). With it on,
  each lane is one row across all layers: nodes are sorted by lane in each
  layer, and the output has one `PlacedLane` per lane, the full width of the
  graph. With it off, lanes are bands per layer, as before.

## 0.6.1

A patch release with the repair of AURORA-T-0014. Nothing is removed or
renamed.

- `LogView` no longer panics when it is removed while a frame callback is
  pending (found by Brokkr: a logs panel rebuilt on each read). The callback
  reads its element with `try_get_untracked`. `Menu` had the same read in its
  focus callback, and has the same repair.
- `Dag` cancels a pending select (the wait for a second click) when it goes.
- `tests/aurora_t_0014.rs` checks that no frame callback reads a node or a
  signal with a read that panics. The gallery's LogView has an "Add a line
  and rebuild" button: before the repair each click panicked.

Brokkr can rebuild its logs panel freely again.

## 0.6.0

The repairs of AURORA-T-0013, the defects that the Skadi migration to 0.5.0
found, and of AURORA-T-0012. The numbers are the items of AURORA-T-0013.
`tests/aurora_t_0013.rs` has a test for each item.

### AppShell

- **1.** The drawer state is in the context: `use_app_shell()` gives an
  `AppShellNav` (`is_open`, `open`, `close`, `toggle`, `open_signal`), or give
  the shell your own signal with `nav_open`. Close the drawer on a route
  change with `use_app_shell().map(|n| n.close())`. The drawer closes when the
  window gets wider than the breakpoint, and the page under an open drawer
  does not scroll.
- **2.** `main_id` and `main_class` for the `<main>`. With an id, `<main>` has
  `tabindex="-1"`, so a skip link moves focus to it.
- **3.** `tokens.css` no longer styles `#main` (it set `height: 100%`).
- **4.** `skip_link="Skip to content"`: a skip link, the first Tab stop of the
  shell, shown only with focus. It goes to `main_id` (default `"main"`).
- **5.** `breakpoint` (px): the width below which the sidebar is a drawer.
  The default is `APPSHELL_BREAKPOINT` (768).
- **21.** The callback that focuses the open drawer no longer reads a disposed
  node after the shell is gone.

Skadi can now remove `close_drawer()`, the `:has()` scroll lock, the Effect
that sets the id of `<main>`, the `#main { height: auto; }` rule and its own
skip link.

### Theme toggle and segmented control

- **7.** The marked item is clear in every theme: an accent tint, an accent
  ring and bold accent text. The contrast test checks it.
- **8.** `.cl-segmented__item` has `font: inherit` and a focus ring.

### Inputs

- **9.** `TextInput`, `Select`, `Textarea`, `PasswordInput` and `NumberInput`
  take `description` (a help line under the field, in `aria-describedby`) and
  `described_by` (more ids). `required` marks the label with `*`. New:
  `autofocus` (`TextInput`, `Select`, `Textarea`, `PasswordInput`),
  `maxlength` (`TextInput`, `Textarea`, `PasswordInput`), `min`, `max`,
  `step` (`TextInput`), `aria_label` (`PasswordInput`, `NumberInput`).
- **11.** `Select`'s `options` and `option_pairs` take a signal or a closure;
  the select shows new choices when they change.
- **20.** A focused input has a 2px ring, not only a border colour.

### Buttons and chips

- **10.** `Chip`'s `count` takes a signal or a closure.
- **12.** `ActionIcon` has `aria_label`, `disabled` and `button_type`, and is
  `type="button"` by default.
- **13.** `Button`'s `title` and `aria_label` take a signal or a closure.

### States, tables, dialogs, toasts

- **14.** The link of `Empty` is underlined.
- **15.** `ToastStack` keeps two live regions on the page (polite for info,
  success and warning; assertive for errors) and reads each new toast there.
  The toasts on screen are no longer live regions of their own.
- **16.** `Modal`, `Drawer` and `ConfirmDialog` move to the end of `<body>`
  when they open, so no rule of the page reaches the fixed scrim.
  `in_place=true` keeps a dialog where it is.
- **17.** `ConfirmDialog` takes `initial_focus` (`"cancel"`, the default, or
  `"confirm"`) and `alert` (`role="alertdialog"`, the message as its
  description, no close on a scrim click).
- **18.** `Pagination` takes `disabled` and `busy` (`aria-busy`, a small
  spinner, the controls off).
- **19.** In a `fixed` table, a cell with `colspan` (a message row,
  `TableEmpty`) wraps instead of being cut. The class `cl-wrap` lets any cell
  wrap.

### New components (22)

`Checkbox`, `FileInput`, `Slider`, `Combobox` (in `controls.rs`),
`Disclosure` and `Accordion`, `Skeleton`, and `Loader` sizes (`size="xs"`,
`"sm"`) with an optional `label`. The gallery shows each one. Pure helper:
`combobox_matches`.

### Hlin (AURORA-T-0012)

`HLIN_CSS` includes `graph.css`: in a Hlin front end, `aurora.graph` drew its
graph as black boxes. A test draws each view of `AuroraPack` and checks that
its classes are styled in `HLIN_CSS`.

### Docs

The READMEs name 0.5 and hlin-ui 0.1, and say that `DesignPack` has thirteen
methods.

### Breaking

- `Select`'s `options` and `option_pairs`, `Chip`'s `count`, and the `title`
  and `aria_label` of `Button` and `ActionIcon` are signals now. A `Vec`, a
  number or a `String` still works, as do the calls in Skadi and Kairos.
- `ActionIcon` is `type="button"`: in a `<form>` it no longer submits. Give
  `button_type="submit"` for the old behaviour.
- A dialog is no longer in the page where it is written. A rule that styled
  it through a page ancestor no longer applies; use `in_place=true`.
- `Loader` is a `<span>` (inline-block), and hidden from screen readers unless
  it has a `label`.
- `ToastKind::role()` is the role of the live region, not of the toast.

## 0.5.0

The opt-in **hyper** theme (AURORA-T-0010): neon hues on a dark base, with a
soft glow on accents. A product gets it only if it asks: see "Hyper theme" in
the README.

- `style/hyper.css` and the const `HYPER_CSS`. It is not in `AURORA_CSS`.
  `write_hyper_css(dir)`, `aurora-css <dir> --hyper` and
  `AuroraStyles hyper=true` load it.
- `Theme::Hyper` (`"hyper"`). `ThemeToggle hyper=true` adds a Hyper button;
  with no prop the toggle is Light / Dark / System as before.
  `toggle_choices(hyper)` gives the buttons, `Theme::is_dark_base()` says if a
  theme has a dark base, and `hyper_available()` says if the hyper stylesheet
  is on the page. With no hyper stylesheet, a stored `"hyper"` is `System`.
- `THEME_INIT_SCRIPT` accepts `"hyper"`. **Copy the new script** into the
  `<head>` of your `index.html` (the README has it); the old one still works
  for light and dark.
- `Dot` sets its colour as `color` too, for the glow.
- The contrast test checks hyper with the same AA rules as light and dark.

**Breaking:** `Theme` has a new variant. A `match` on `Theme` with no `_` arm
needs a `Theme::Hyper` arm.

## 0.4.2

A patch release with the repairs of AURORA-T-0008: the defects that the
Cloacina migration found, and that 0.4.1 kept. Nothing is removed or renamed.
The numbers are the items of AURORA-T-0008. `tests/aurora_t_0008.rs` has a
test for each item.

- **1.** `Button bad=true` colours the `subtle` and `default` variants too: the
  danger text colour, and a danger tint on hover. (0.4.1 coloured only
  `filled` and `light`.)
- **2.** The placeholder of a password input has normal letter-spacing. The
  wide spacing is for the bullets only.
- **3.** `StatTile` has a `text` prop for a value that is text (a name,
  "just now"): a smaller size (`--fs-xl`), on one line, with an ellipsis. The
  full value is the `title`. The gallery has two examples.

Cloacina can now remove the "Workarounds for Aurora 0.4" rules from its
`ui/style/app.css` (`.cl-btn--bad.cl-btn--subtle`, `.cl-btn--bad.cl-btn--default`,
the password placeholder rule, `.app-stat-text`).

## 0.4.1

A patch release with the repairs of AURORA-T-0007: the defects that the
Weir, Brokkr and Kairos migrations to 0.4.0 found. Nothing is removed or
renamed, and each 0.4.0 call shape still compiles. The numbers are the items
of AURORA-T-0007. `tests/aurora_t_0007.rs` has a test for each item.

### Inputs

- **1.** `mono=true` on `TextInput` and `Textarea` now sets the mono font. A rule
  `.cl-input.cl-mono` comes after `.cl-input` in `components.css`.
- **2.** `Select` has an `aria_label` prop, on the `<select>` itself. (`attr:` still
  goes on the wrapper `<div>`.) `TextInput` and `Textarea` have it too.
- **8.** `Select` with a value that no option has, and no placeholder, shows the
  first option, as a native select does. The `value` signal is not changed.
  `select_shown_value` is the rule.
- **12.** `error` of `TextInput`, `Select`, `Textarea`, `NumberInput` and
  `PasswordInput` is a `Signal<String>`: a `String`, a `&str`, a signal or a
  closure. The message, the red border, `aria-invalid` and
  `aria-describedby` follow it. The five inputs have an `id` prop, so a label
  outside the component can point at the control.

### Layout and states

- **3.** `SimpleGrid` collapses: at most 2 columns below 768px, one below 480px.
  The count of columns is the CSS variable `--cl-cols`, not an inline
  `grid-template-columns`. `fixed=true` keeps the count at every width.
- **9.** `Meter indeterminate=true`: a bar for work of unknown length. It is a
  `role="progressbar"` with no value, named by `label` (default "Loading").
  With reduced motion it is a still bar. `value` is now optional.
- **10.** `Chip` is a `type="button"` with `aria-pressed`.
- **11.** `Group` has an `align` prop: `"start"`, `"center"` (default), `"end"`
  (the bottom: a labelled field and a button line up), `"baseline"`,
  `"stretch"`.
- **20.** `Empty` has a next step: `hint` (a line under the message), `href` and
  `link` (a link, "Read how" by default), and children (an action).

### Data components

- **6.** `FeedRow` with no `at` and no `time` has no time column, and no 64px gap.
  `keep_time_slot=true` keeps the empty column, to line up with rows that
  have a time.
- **7.** A long `sub` (or delta) line of `StatTile` wraps inside the tile, even a
  word with no break (`overflow-wrap: anywhere`, `min-width: 0`).
- **14.** `Pagination` has `show_range` (default true) and `range_label`, a
  `Callback<PageRange, String>` that makes the range text.

### Frame and dialogs

- **4.** The `title` of `Modal`, `Drawer` and `ConfirmDialog` is a
  `Signal<String>`: a string, a signal or a closure
  (`title=move || format!("Delete {}?", name.get())`).
- **13.** With an `AppShell` that fills the page, `<html>` has `scroll-padding-top`
  (the header height and a little air), so an anchor or `scrollIntoView`
  does not put its target under the sticky header.
- **18.** `ConfirmDialog` has a `notice` slot: content between the message and the
  impacts list, such as a warning. The children stay after the list.

### Motion

- **5.** `.cl-pulse` stops when the OS asks for less motion, wherever it is used
  (the guard was only inside `.cl-dag`).

### Graph

- **15.** A `Dag` edge has `data-style` (the style name), `data-from` and `data-to`.
  The marker ids are stable: `{id}-arrow-{style}` (`dag_marker_id`), with a
  new `id` prop on `Dag` (default a unique `cl-dag-N`, also the id of the
  `<svg>`). Before, the marker ids held the index of the style.
- **16.** In `Dag`, the second click of a double click no longer selects again.
  With `defer_select=true`, a click waits 250ms (`DOUBLE_CLICK_MS`) before
  `on_select`, and a double click runs only `on_open`. (`click_intent` is
  the rule; the timing itself is not tested.)
- **17.** A node and its "+N" badge are in one `<g class="cl-dag__item"
  data-node="…">`. The hover covers both, the badge dims with its node, and
  `[data-node=id] .cl-dag__more` finds it. The badge is not inside the
  node's `role="button"`, because a button in a button has no accessible
  name of its own. `.cl-dag__nodes` now holds the items, not the nodes.

### Docs

- **19.** The README gives a trunk path with no global install: a small helper crate
  in the product's workspace that calls `write_css` (leptos-free, it shares
  the `Cargo.lock`). The install line of the `aurora-css` bin pins the
  version. `cargo run -p colliery-io-aurora` works only in this repository,
  and the docs now say so.

### Tests

- The components render to HTML in native tests: `leptos` with `ssr` and
  `any_spawner` are dev-dependencies. A dialog no longer reads the focused
  element outside a browser.
- Not tested in Rust: the cascade at run time (items 1, 3, 7, 13 are checked
  in the stylesheet) and the timing of a double click (item 16).


## 0.4.0

Aurora Dark is now **Aurora**. It has a light theme and a dark theme. The
crate name `colliery-io-aurora` and the repository name do not change.

### Changes that can break a product

Do these when you move to 0.4.0.

1. **The removed widgets.** `NodeReadiness`, `InputTable`, `StaleInputsBanner`,
   `StateCounts`, the model `widgets::Input`, `STALE_MS`, `format_ago`,
   `is_stale` and `freshness_pct` are gone, with their CSS (`cl-state-count`,
   `cl-readiness*`, `cl-input-table*`). No Colliery product used them. Use
   `RelativeTime` or `format_relative` for "time ago", and `SegmentedBar` or
   `Pill` for counts per state.
2. **`token::*` are CSS variables.** `token::ICE` is now `"var(--ice)"`, and
   not `"#7fb2ff"`. Code that adds text to a token no longer makes a colour.
   For example, `format!("{}7a", token::ICE)` makes the invalid
   `var(--ice)7a`. Use `tint(token::ICE, 48)`. Code that compares two tokens
   still works.
3. **The page follows the theme of the operating system.** A colour that a
   product writes itself (a hex value in its CSS, an `rgba(255,255,255,…)`
   overlay) looks wrong in the light theme. Move it to a token. Until then,
   put `data-theme="dark"` on `<html>` to keep the dark theme.
4. **`AppShell` fills the page.** It has a sticky header and sidebar, and
   `<header>` and `<main>` elements. An app that has its own `<main>` inside
   `AppShell` now has two. Below 768 px the sidebar is a drawer behind a menu
   button.
5. **`Modal` closes with Escape** and moves the focus. Use `locked` to stop a
   close while work runs.
6. **`Button` markup.** The label is in `<span class="cl-btn__label">`, and the
   button has `aria-busy`. Check CSS that targets a direct child of `.cl-btn`.
   `variant="primary"` now draws as `filled`.
7. **`CopyButton`** says "Copied", and not "Copied!". It shows nothing when the
   browser has no Clipboard API, for example on a page served over plain HTTP.
8. **`PasswordInput`.** The title of the reveal button is "Show password" or
   "Hide password", and not "Toggle visibility".
9. **`Graph`** is a wrapper over the new `Dag`. Its API does not change, but
   the layout and the look of the nodes do.
10. **Four dark colours are lighter**, so that text and borders meet WCAG AA:
    `--faint`, `--fainter`, `--border-control` and `--edge`.

### Themes and tokens

- Each colour is `light-dark(<light>, <dark>)` in `style/tokens.css`, which is
  the only file with raw colours. A test refuses a raw colour anywhere else.
- With no choice, the theme follows `prefers-color-scheme`. `data-theme="light"`
  or `data-theme="dark"` on `<html>` forces a theme. It needs a browser of 2024
  or later.
- `ThemeToggle` offers Light, Dark and System. The browser keeps the choice
  under `aurora-theme`. The API is in `aurora_leptos::theme`.
- Put `THEME_INIT_SCRIPT` in the `<head>`, before the stylesheet, so that the
  first paint has the correct theme.
- Each status hue (ice, teal, violet, gold, ok, bad, skip, muted) has `--x`,
  `--x-fg` (text on the fill) and `--x-bg` (the fill). The Rust constants are
  `X`, `X_FG` and `X_BG`. `pill_bg` returns the fill.
- New tokens for fields, hover, tooltips, the scrim, shadows and scroll bars.
- A test checks WCAG AA for each pair of text and background in the two themes.

### New components

- **Frame and dialogs:** `AppShell` v2, `SideNav`, `SideNavGroup`,
  `SideNavLink`, `PageHeader` v2 (back link, metadata, actions), `Modal` v2
  (sizes sm to xl, footer, focus trap), `Drawer`, `ConfirmDialog`, toasts
  (`provide_toaster`, `use_toaster`, `ToastStack`), `Tabs` and `TabPanel`,
  `Card`.
- **Graph:** `Dag` does the layout and the interaction: ranks or fixed layers,
  lanes, fewer crossings, selection, hover, keyboard, and a legend. The layout
  is the pure module `graph_layout`.
- **Data:** `StatTile`, `Sparkline`, `SegmentedBar`, `DetailList` and
  `KeyValue`, `SectionLabel`, `CodeBlock`, `LogView`, `FeedList` and
  `FeedRow`, `Table` v2 (`TableRow`, `SortHeader`, `TableEmpty`),
  `Pagination`, `RelativeTime`, `LiveIndicator`, `CopyButton` v2,
  `SecretReveal`, `CenterScreen` and `AuthCard`, `Menu` v2, and 15 icons.

### Inputs and buttons

- `disabled` accepts a bool, a signal or a closure.
- `Button` has `loading`, `button_type`, `href` and `stop_propagation`.
- The fields have `on_input`, `on_change`, `name`, `autocomplete`, `required`
  and `error`. `Select` has `option_pairs` and `placeholder`.
- `attr:` puts each other attribute on the root element.
- `Tooltip` has 4 positions and a delay, and it shows on keyboard focus.

### Accessibility

- `Modal` has `role="dialog"`, `aria-modal` and a label. `PageHeader` has an
  `<h1>`. Each field label points to its control.

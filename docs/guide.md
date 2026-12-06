# Guide

Every official adkos interface looks and reads the same: the website
[adkos.dev](https://adkos.dev), the terminal, the system screens and the
tools around adkos, such as `adkos-usb`. This guide says how to use the
tokens; their values live only in [`tokens.toml`](../tokens.toml).

## Principles

- **Quiet and technical.** Text, lines and one accent colour do the work. No
  gradients, no shadows on content, no decoration that carries no meaning.
- **One typeface.** IBM Plex Mono (`font.family`) for everything: headings,
  body, controls and code, in two weights, regular and medium.
- **Square.** No rounded corners. Sections are separated by one-pixel lines,
  not by cards or shadows.
- **The accent is rare.** It marks what matters now: the section label, the
  primary action, focus, the cursor and success. A screen has at most one
  filled accent button.
- **Light and dark follow the system,** with the same token names in both.
- **Motion is short** (`motion.fast` or `motion.slow`, never longer) and off
  when the system asks for reduced motion.
- **Readable for everyone.** Text keeps a contrast of at least 4.5:1 on the
  colours it sits on; `tokens.toml` lists the pairs and the generator
  refuses a change that breaks one. Status is never told by colour alone: it
  also has a word or a mark (`[x] done`, `error: …`).

## Type

- Body text is `text-size.sm` in apps and `text-size.base` on the web, with
  `font.line-height-body`.
- Headings use the medium weight and `font.line-height-heading`: `md` for a
  section, `lg` for a sub-page, `xl` for a screen. The `display` sizes are
  for the web only.
- Section labels are `xs`, medium, upper case, in `accent`, and numbered:
  `01 · STICK`.

## Space and size

- Every gap is a step of `space`; nothing in between.
- The window or page margin is `space.step-6` on a desktop and
  `space.step-4` on a phone.
- Controls are `size.control-sm`, `control-md` or `control-lg` tall.
- Borders and separators are `size.border` wide; the focused control has a
  `size.focus-ring` ring in `accent`.

## Components

- **Section:** a `line` above, the numbered label, then a `md` heading.
- **Primary button:** `accent` fill, `on-accent` text, medium weight; under
  the pointer, `accent-hover`. One per screen, for the action the screen
  exists for.
- **Secondary button:** `surface` fill, `line-strong` border, `text`.
- **Destructive button:** `surface` fill, `danger` border and text, and a
  `danger-soft` fill under the pointer or pressed. It acts only after the
  person typed or confirmed what will be destroyed.
- **Text field:** `surface-sunk` fill, `line-strong` border, a cursor in
  `accent`.
- **Selection and pressed controls:** `accent-soft`.
- **Disabled:** `text-faint`, and the control does not react.
- **Terminal and code:** `surface-sunk`, a `>` prompt in `accent`, errors as
  `error: …` in `danger`, warnings in `warn`.

## Words

- Short sentences, plain words, the active voice. Say what happens, not what
  the program is.
- Name the action on its button: "Erase and write the stick", not "OK".
- Say what is about to be lost before it is lost, and how to undo it when
  that is possible.
- Errors say what failed and what to do next. No exclamation marks, no
  blame, no jokes.
- Sentence case everywhere, except section labels.

## In code

- **Rust:** the `adkos-design` crate. `LIGHT` and `DARK` are the two
  palettes, with one field per colour; every other group is a module of
  constants, such as `space::STEP_6` or `font::FAMILY`. The crate is
  `no_std` and has no dependencies, so the adkos base can use it as well as
  any desktop app.
- **Web:** [`css/tokens.css`](../css/tokens.css), one custom property per
  token: `--acp-bg`, `--acp-space-step-6`, `--acp-font-family`. Colours use
  `light-dark()`, so the page follows the system theme; setting
  `color-scheme` on the root element forces one. Add a fallback after the
  family: `font-family: var(--acp-font-family), monospace`.
- **A toolkit without either:** read `tokens.toml`, which any TOML parser
  understands, rather than copying values by hand.

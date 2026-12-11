# adkos design

The design system of [adkos](https://github.com/adkosdev/adkos): one look and
one voice for every official adkos interface, from the website
[adkos.dev](https://adkos.dev) to the terminal, the system screens and tools
such as [adkos-usb](https://github.com/adkosdev/adkos-usb).

Quiet and technical: IBM Plex Mono for everything, one teal accent, square
corners, one-pixel lines and numbered section labels, in light and dark.

## What is here

- [`tokens.toml`](tokens.toml): the single source of truth for colour, type,
  space, size and motion. Each token says what it is for.
- The `adkos-design` Rust crate ([`src/`](src)): the tokens as constants,
  `no_std` and without dependencies, for the adkos base and for apps.
- [`css/tokens.css`](css/tokens.css): the tokens as CSS custom properties for
  the web, following the system's light or dark theme.
- [`docs/guide.md`](docs/guide.md): the principles, the components and how
  the words should read.

The crate and the CSS are generated from `tokens.toml`, so a colour changed
there changes everywhere.

## Using it

In Rust, depend on the crate from this repository, pinned to a commit:

```toml
[dependencies]
adkos-design = { git = "https://github.com/adkosdev/design", rev = "<COMMIT>" }
```

```rust
use adkos_design::{DARK, LIGHT, space};

let colors = if system_is_dark { DARK } else { LIGHT };
let margin = space::STEP_6;
```

On the web, include `css/tokens.css` and use the properties:

```css
body {
  background: var(--acp-bg);
  color: var(--acp-text);
  font-family: var(--acp-font-family), monospace;
}
```

## Changing a token

1. Edit `tokens.toml`.
2. Run `cargo xtask gen`. It rewrites `src/generated.rs` and
   `css/tokens.css`, and refuses tokens that are malformed or that break one
   of the contrast pairs listed at the end of `tokens.toml`.
3. Look at the change in light and dark, and commit the three files together.

## Development

Every pull request runs the same checks as CI (`ci-fast`), with the
toolchain pinned in `rust-toolchain.toml` and the tools pinned in the
workflow (Dependabot does not bump them):

```sh
cargo install --locked cargo-deny@0.20.2 cargo-machete@0.9.2 cargo-vet@0.10.3
```

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo xtask check
cargo deny --locked check
cargo machete
cargo vet --locked
```

Pull requests are small, have one goal and are merged with squash once
`ci-fast` passes.

## Known debt

- The font files are not shipped: each interface embeds IBM Plex Mono
  itself. The crate should offer the regular and medium faces, with their
  SIL Open Font License, so that every app uses the same files.
- `line-strong` reaches only about 1.9:1 (light) and 1.75:1 (dark) on
  `surface`, below the 3:1 that WCAG asks of control borders. The colours come from
  adkos.dev, so raising them changes the website too.
- `accent` on `surface-sunk` in light is 4.36:1, so the terminal prompt `>`
  is just under the 4.5:1 of text. It is a single mark next to the text it
  introduces; it goes with the previous item.
- A token named after a Rust keyword (such as `type`) is not refused by
  `cargo xtask gen`; the generated crate then fails to compile, which CI
  catches. Raw identifiers would fix it, but no token needs one yet.
- `ci-fast` is not a required check: branch protection needs a public
  repository or a paid plan, so merging waits for a green run by hand. It
  goes away when the repository is made public.

## License

MIT or Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)), so any app or website can use the tokens.
The licences grant no rights to the name "adkos". IBM Plex Mono, named here,
is under the SIL Open Font License 1.1 and is not included.

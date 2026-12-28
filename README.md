# p3-demo

Explore [panes](https://github.com/jostled-org/panes) layouts, widgets and charts with [palette-core](https://github.com/jostled-org/palette-core) themes. The capability dashboard uses [Pedant](https://github.com/jostled-org/pedant) to trace findings through this repository’s history.

## Demos

| Demo | Try it | Pages URL or local command |
|---|---|---|
| [Capability history](#capability-history) | Follow a finding from a commit to the matching Rust or JavaScript source | [Dashboard](https://jostled-org.github.io/p3-demo/dashboard/) |
| [CSS showcase](#css-showcase) | Compare 31 themes and toggle WCAG AA adjustments | [Theme showcase](https://jostled-org.github.io/p3-demo/) |
| [Browser layout explorer](#layout-explorers) | Rearrange panels in WebAssembly | [Layout explorer](https://jostled-org.github.io/p3-demo/wasm/) |
| Terminal | Explore the same presets in ratatui | `cargo run --bin panes-demo` |
| Desktop | Run the native egui explorer | `cargo run -p panes-egui-demo` |

## Capability history

**When did Pedant first detect file writes?** Choose **Trace file writes**. At [`b3addd4`](https://github.com/jostled-org/p3-demo/blob/b3addd45f22aa8c327fcd27f292f98c607b1758e/demo-presets/src/persist.rs#L19), the layout saver calls `create_dir_all` to make the directory for a snapshot. Step back one revision and the filter returns zero matches. Step forward to see the call again.

**What does “New” mean?** The parent scan had no matches in that category. Pedant 0.34.0 missed an [earlier `fs::write` in the CSS generator](https://github.com/jostled-org/p3-demo/blob/ac2e879e361f5e28e773a63325c92dbda650c41c/src/bin/generate_css_demo.rs#L655). See **About this data** or [Pedant issue #90](https://github.com/jostled-org/pedant/issues/90) for known limitations.

![The dashboard shows ten findings at b3addd4 and highlights create_dir_all in the layout saver.](dashboard/preview.png)

- Select a bar or focus the chart and use `←` / `→`. `Home` and `End` jump to the ends of the timeline. **Latest** selects the last commit included in the build.
- Combine a capability with a language tab. **Clear filter** resets both. Select a row or press `Enter` in the grid to inspect the source at that revision.
- Change the theme to recolor the chart and syntax highlighting. On wide screens, drag the divider or focus it and use `←` / `→`. Press `Enter` to reset the split.

The build scans committed Rust application sources and `wasm-demo/www/app.js` in first-parent order through `HEAD`. It excludes working tree edits, tests, dependencies and generated bindings. Pedant supplies syntactic matches, category changes and default gate verdicts. Syntect identifies source tokens at build time. A missing historical scan breaks the comparison with its neighbors. A failed scan at `HEAD` stops the build.

## CSS showcase

Use `←` / `→` to switch themes, `W` to toggle WCAG AA adjustments and `?` for help. Compare CSS custom properties, gradients, syntax highlighting, diffs, editor colors and ANSI swatches.

## Layout explorers

The terminal, egui and browser demos share layout presets, including a custom grid with mixed spans. Try a dynamic preset, add a panel and drag a boundary. Watch the layout animate and check the change counts. The native demos share a snapshot at `~/.config/p3-demo/layout.json`. The browser saves its layout and theme in local storage.

| Input | Action |
|---|---|
| `←` / `→` | Previous / next preset |
| `↑` / `↓` | Previous / next theme |
| `Tab` / `Shift+Tab` | Focus the next / previous panel |
| `Shift` + `H` / `J` / `K` / `L` | Focus left / down / up / right |
| `a` / `d` | Add a panel / remove the focused panel in dynamic presets |
| `c` | Collapse or expand the focused panel |
| `[` / `]` | Swap the focused panel backward / forward |
| `=` / `-` | Increase / decrease width |
| `+` / `_` | Increase / decrease height |
| Click, drag a boundary or scroll | Focus a panel, resize or scroll the layout |
| `?` | Toggle help |
| `q` / `Esc` | Quit the terminal demo |

## Build the web demos locally

Use a full Git checkout with Rust, Bash, jq and base64. From the workspace root, install the WASM target, the pinned analyzer and the wasm-bindgen CLI matching `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install pedant --locked --version '=0.34.0'
version=$(cargo tree --locked -p wasm-bindgen --target wasm32-unknown-unknown --depth 0 --prefix none --format '{p}' | awk 'NR == 1 {print substr($2, 2)}')
cargo install wasm-bindgen-cli --locked --version "=$version" --root target/tools
bash dashboard/build.sh
```

Open `target/site/dashboard/index.html` directly in a browser. The dashboard runs offline in one file. Only external links need a connection.

To build the CSS showcase and browser layout explorer alongside the dashboard, run the following commands and serve `target/site/` over HTTP. The [Pages workflow](.github/workflows/pages.yml) publishes all three on pushes to `main`.

```sh
cargo run --locked --release --bin generate-css-demo -- target/site/index.html
cargo build --locked --release -p panes-wasm-demo --target wasm32-unknown-unknown
mkdir -p target/site/wasm
target/tools/bin/wasm-bindgen --target web --no-typescript --out-dir target/site/wasm/pkg \
  target/wasm32-unknown-unknown/release/panes_wasm_demo.wasm
cp wasm-demo/www/* target/site/wasm/
```

## Verify the dashboard

```sh
cargo test --workspace --locked
bash dashboard/tests/history-build.sh
bash dashboard/tests/highlight.sh
```

After building the dashboard, start ChromeDriver on port 9515 and run `bash dashboard/tests/browser.sh` in another terminal. Set `CHROMEDRIVER_PORT` to use a different port.

## License

Choose either the [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE).

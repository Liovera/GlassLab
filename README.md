# GlassLab

Windows 7 Aero for [Slint](https://slint.dev) apps, and a lab to work on it.

- `ui/aero.slint`: the widgets. A glass window frame with Windows 7's caption, title glow and see-through caption buttons
  (its 96 and 120 dpi sets), the frame alone (`AeroFrame`), command buttons and links, checkboxes, text boxes, drop-down lists, scroll bars, the progress bar, text on the glass (`GlassText`).
- `src/lib.rs`: the window helpers they need (rounded corners, dragging by the caption), and `own_glass`:
  our own glass after Figma's (`src/frosted.rs`, fitted by the lab), drawn from what's behind the window (`src/behind.rs`; on Windows 11 live, by the GPU: `src/live.rs`).
- `docs/ux-guide.md`: what Microsoft's Windows 7 UX guide asks of these controls and of a window made with them: sizes,
  spacing, keys, wording, colours; and where GlassLab differs.
- `src/shell32.rs`: Windows' own icons, cursors and pictures (shell32, imageres and 18 other system files), all in the
  library, called by name.
- `src/icons.rs`: more pictures of the time in sets, called the same way: Windows Vista and 7, Windows Live Messenger,
  MSN's emoticons, Crystal, Oxygen, Farm-Fresh, flag orbs and more. Whose they are: `docs/icon-credits.md`.
- `web/` and `src/web.rs`: the same look for a web page in a WebView (`aero.css`, `glass.js`): Windows 7 controls,
  [AeroXP](https://github.com/Sennanon87/AeroXP)'s icons, green Play orb and Basic frame, a startup intro and light ribbons.
- `web/7.css` (`web::SEVEN_CSS`): [7.css](https://github.com/khang-nd/7.css), Windows 7's light controls and windows for plain
  HTML; it styles only what is inside an element with the class `win7`.
- `lab/`: the test gallery: every widget, state, glass colour and icon in one glass window, and the web theme on a page of
  its own; with the references the look is matched against in `lab/ref`.

## Using it

```toml
# Cargo.toml
[dependencies]
glass_lab = { git = "https://github.com/Liovera/GlassLab" }
```

```rust
// build.rs: "@aero" is ui/aero.slint in Cargo's checkout of this repo
let aero = std::env::var("DEP_GLASS_LAB_UI").unwrap();
slint_build::compile_with_config("ui/app.slint",
    slint_build::CompilerConfiguration::new().with_library_paths([("aero".into(), aero.into())].into())).unwrap();
```

```slint
import { AeroWindow, TButton } from "@aero";
```

Give the window `no-frame: true` and a transparent background, call `glass_lab::round_corners` on its HWND once it is
shown and `glass_lab::own_glass` to draw its glass (keep what it returns as long as the window). Give
`AeroWindow`'s `drag` callback the glass's `dragger()`: the glass is drawn all the way as the window moves.

To follow Windows' "Turn off all unnecessary animations", re-export the `Aero` global (`export { Aero } from "@aero";`) and:

```rust
ui.global::<Aero>().set_animations(glass_lab::animations());
```

Windows' own icons, by system file and resource id, drawn for the size asked for:

```rust
ui.set_icon(glass_lab::shell32::image("shell32.dll/16.ico", 32).unwrap());  // an `in property <image> icon`
```

An app that calls it gets the whole pack, 38 MB, in its exe. The sets in `icons` are packs of their own, so an app gets
only those it uses:

```rust
ui.set_icon(glass_lab::icons::MSN.image("original/smile.png", 32).unwrap());
```

## The lab

```powershell
cargo run -p lab              # the gallery, over the desktop
cargo run -p lab -- --web     # the web theme's gallery, in the browser; it lists any CSS rule it has no sample for
cargo run -p lab -- --7css    # 7.css's gallery, in the browser
cargo run -p lab -- --shell32 # every icon and set with its name, in the browser; a click copies the name
cargo test --workspace        # fails when a widget or an icon is missing from the gallery
cargo run -p lab -- --win7    # over the Windows 7 reference's lake at 125 %; then lab/win7.ps1 diffs the caption
cargo run -p lab -- --compare # over Figma's sample photo; then lab/compare.ps1 diffs the glass
```

## Planned (not started)

GlassLab as a full app that skins other programs: pick an installed one, such as Discord, WhatsApp or Spotify, and give it
the Aero look, with the same themes, buttons, sliders and icons as here.

- Many UI technologies, not only Slint and the one WebView2 page `web/` is written for today: Electron, CEF and WebView2
  apps first, as CSS and a script can restyle them, then native ones (WinUI, WPF, Qt, Win32), each as far as it allows.
- The shared look (colours, controls, icons, glass) kept apart from what is specific to one app, so supporting another
  app means adding a skin for it, not changing the library.

## Credits

The icons, the green Play orb and the Basic (non-glass) window frame in `web/aero.css` come from
[AeroXP](https://github.com/Sennanon87/AeroXP) by Sennanon87; they were copied once into
`lab/ref/aeroxp` and are kept as they were then, not updated with AeroXP.

`web/7.css` is [7.css](https://github.com/khang-nd/7.css) by Khang Nguyen Duy, under the MIT licence (at the file's top): its
scoped build (`npm ci`, `node build.js`, `dist/7.scoped.css`) from commit 76d29ab, newer than its npm release 0.21.1.
The scroll bars in `ui/aero.slint` follow it, with its grips (`ui/grip.png`, `ui/grip-h.png`).

The pictures in `src/shell32.bin` are Microsoft's, from Windows' system files. The sets in `src/icons` have their owners
and licences in [docs/icon-credits.md](docs/icon-credits.md).

GlassLab is free and makes no money.

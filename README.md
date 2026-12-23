# GlassLab

Windows 7 Aero for [Slint](https://slint.dev) apps, and a lab to work on it.

- `ui/aero.slint`: the widgets. A glass window frame with Windows 7's caption, title glow and see-through caption buttons
  (its 96 and 120 dpi sets), the frame alone (`AeroFrame`), command buttons, checkboxes, the progress bar, text on the glass (`GlassText`).
- `src/lib.rs`: the window helpers they need (rounded corners, dragging by the caption), and `own_glass`:
  our own glass after Figma's (`src/frosted.rs`, fitted by the lab), drawn from what's behind the window (`src/behind.rs`).
- `web/` and `src/web.rs`: the same look for a web page in a WebView (`aero.css`, `glass.js`): Windows 7 controls,
  [AeroXP](https://github.com/Sennanon87/AeroXP)'s icons, green Play orb and Basic frame, a startup intro and light ribbons.
- `lab/`: the glass window alone, to work on the effect and the frame quickly, with the references it is matched
  against in `lab/ref`.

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

## The lab

```powershell
cargo run -p lab              # over the desktop
cargo run -p lab -- --win7    # over the Windows 7 reference's lake at 125 %; then lab/win7.ps1 diffs the caption
cargo run -p lab -- --compare # over Figma's sample photo; then lab/compare.ps1 diffs the glass
```

## Credits

The icons, the green Play orb and the Basic (non-glass) window frame in `web/aero.css` come from
[AeroXP](https://github.com/Sennanon87/AeroXP) by Sennanon87; they were copied once into
`lab/ref/aeroxp` and are kept as they were then, not updated with AeroXP.

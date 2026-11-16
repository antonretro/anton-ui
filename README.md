# anton-ui

The shared look for the AntonSuite desktop apps: AntonCut, SMW Studio and
whatever comes next. One place for colours, corner sizes, spacing, type sizes,
the interface font and the common widgets, so every app looks like part of the
same family and a change here reaches all of them.

## What is in it

| Part | What it gives an app |
|---|---|
| `theme` | Colours, sizes, fonts, `apply`/`init_ctx`, and widgets: panel frames, header strips, folding section headers, settings rows, sliding tabs (`segmented`) and switches |
| `chrome` | Window defaults, the top ribbon, Home page, Preferences/About windows, status bar and file shortcuts |
| `apps/anton-template` | A starter app to copy when beginning a new suite app |

Colours that only one app needs (AntonCut's clip and playhead colours, for
example) stay in that app, not here.

## Using it

Apps find the kit by a path beside their own folder:

```toml
anton-ui = { path = "../../../anton-ui/crates/anton-ui" }
eframe = { version = "0.31", default-features = false, features = ["wgpu", "default_fonts"] }
```

The kit does not pick a renderer. Each app chooses `wgpu` or `glow` on its own
`eframe` line.

Then, once at start-up:

```rust
anton_ui::theme::init_ctx(&cc.egui_ctx);
```

## Who uses it

- AntonCut (`AntonRetro-Editor/crates/retrocut-app`)
- SMW Studio (`SMW-Studio/crates/smw-app`)

After changing the kit, build both before committing.

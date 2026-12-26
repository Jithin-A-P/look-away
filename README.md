# LookAway

A lightweight, native macOS **Rust** menu-bar app featuring **5 selectable animated vector avatars**—**Pipo the Owl**, **Momo the Cat**, **Boba the Frog**, **Mochi the Bunny**, and **Miso the Dog**—that float above any app (including fullscreen spaces) to remind you to **blink fully** and **look away** from your screen.

No Electron, no Dock icon clutter, no external image assets—just pure Retina AppKit + CoreGraphics drawing compiled into a tiny native binary.

---

## Meet the Avatars

Switch companions anytime from the menu bar under **Avatar**. Your choice updates the blink overlay, the 20-20-20 horizon scene, and the matching Light/Dark Mode menu bar template icon—and persists automatically to your config file.

| Avatar | Config Key | Style | Break Scene |
| :--- | :--- | :--- | :--- |
| **Pipo the Owl** *(Default)* | `owl` | Sage-slate plumage, ear tufts, scalloped belly, honey beak | Twilight pine hills & wooden branch |
| **Momo the Cat** | `cat` | Warm ginger tabby, pointed pink ears, whiskers, swaying curled tail | Golden-hour window sill cushion & sunset rooftops |
| **Boba the Frog** | `frog` | Matcha-sage plump frog, raised expressive eyes, gentle smile | Misty dawn lotus pond & floating lilypad |
| **Mochi the Bunny** | `bunny` | Soft cream-oat bunny, tall blush-lined ears, fluffy cotton tail | Pastel morning meadow & clover daisies |
| **Miso the Dog** | `dog` | Honey-caramel pup, floppy ears, cream muzzle, coral collar, wagging tail | Sunny park hill & woven picnic mat |

---

## Eye-Health Research Behind the Default Intervals

| Metric | Finding | Source / Note |
| :--- | :--- | :--- |
| **Normal spontaneous blink rate** | **15–20 blinks/min** (every **3–4 s**) | Optometric baselines (CAO, clinical dry-eye reviews) |
| **Screen-use blink rate** | Drops to **5–7 blinks/min** (every **8–12 s**) with significantly more *incomplete* blinks | Digital Eye Strain (DES) studies; cognitive load + lid geometry |
| **Tear film break-up onset** | Begins within **5–10 s** of staring without a complete blink | Tear-film stability literature |
| **Blink-training app trials** | Subtle **1.5 s** visual cue **every 5 s** (e.g., *WinkWell* trial) | Clinical blink-intervention research |
| **Look-away interval (20-20-20)** | Every **20 min**, look **20 ft** away for **20 s** | American Optometric Association; prospective studies report ~59% relief in eye fatigue/burning |
| **Ergonomic gaze angle** | Position screen **15–20° below eye level** | Reduces exposed ocular surface & incomplete blinks |

> **Note on clinical nuance:** Controlled short-term lab studies (e.g., Talens-Estarelles et al., *Optometry and Vision Science*, 2023) found 20-second breaks aren't an instant magic cure inside a 40-minute test, while multi-week adherence studies show real-world symptom relief. Pairing **complete blinks**, **periodic distance breaks**, and **ergonomic screen height** works best.

### Default Settings
- **Blink reminder:** every **8 seconds** *(sweet spot right before the 8–12 s dry-eye drop-off without feeling noisy)*
  - Presets in menu bar: `5s (Clinical Trial / WinkWell)`, `8s (Balanced • Default)`, `10s (Gentle)`, `15s (Light)`, `Off`
  - Two styles: **Peek & Fade** (glides in, full blink squeeze with sparkles, fades out) or **Keep Mascot Perched** (your chosen avatar gently breathes & blinks in the corner)
  - 5 positions: Bottom Right, Bottom Left, Top Right, Top Left, Top Center
- **Look-away break:** every **20 minutes**, lasting **20 seconds**
  - Presets: `15 min`, `20 min (20-20-20 • Default)`, `30 min`, `45 min`, `Off`
  - Break duration: `15s`, `20s (Default)`, `30s`
  - **Smart idle reset:** automatically resets timers if you're away from keyboard/mouse for 2 minutes

---

## Features

- **Pure Background Menu Bar App** (`NSApplicationActivationPolicy::Accessory` / `LSUIElement = true`) with a template icon matching your active avatar that adapts to Light & Dark Mode.
- **5 Selectable Avatars:** pick between **Pipo the Owl**, **Momo the Cat**, **Boba the Frog**, **Mochi the Bunny**, and **Miso the Dog** straight from the menu bar (`Avatar` submenu) with an instant blink preview.
- **Above Everything, Click-Through Blink Overlay:** `NSPanel` configured at `NSScreenSaverWindowLevel` with `CanJoinAllSpaces | FullScreenAuxiliary | Stationary | IgnoresCycle` and `ignoresMouseEvents = true`, so it never steals focus or blocks clicks—even over fullscreen videos or editors.
- **Multi-Monitor Look-Away Break Overlay:** spans all connected displays with an avatar-themed calming backdrop, a distinct animated break scene for each avatar (twilight pine hills, sunset window sill, lotus pond, pastel meadow, or sunny park hill), a matching circular countdown ring, rotating eye-care tips, and **Skip Break** / **Snooze 5 min** buttons.
- **Optional Gentle Chime:** off by default; toggleable in the menu bar.
- **Persistent Settings:** saved automatically to `~/Library/Application Support/LookAway/config.conf`.

---

## Build & Run

```bash
# Run unit tests
cargo test

# Run directly in background (menu bar icon appears)
cargo run --release

# Preview animations immediately
cargo run --release -- --preview-blink
cargo run --release -- --preview-break

# Print the research stats summary
cargo run --release -- --stats
```

### Package as a macOS `.app` Bundle

```bash
chmod +x scripts/bundle_app.sh
./scripts/bundle_app.sh

# Launch the bundle
open target/release/LookAway.app

# Optionally install to Applications (then add to System Settings → General → Login Items)
cp -R target/release/LookAway.app /Applications/
```

---

## Project Structure

- `src/main.rs` — CLI flags and AppKit accessory launch loop
- `src/config.rs` — Settings struct, presets, and config file load/save
- `src/state.rs` — Scheduler state machine, idle handling, and blink/fade easing math
- `src/mascots/` — Procedural Retina vector avatars, per-avatar perches, break scenes, and menu bar icons
  - `mod.rs` — `Mascot` enum, metadata, `MascotPose`, `BreakTheme`, and exhaustive dispatch
  - `primitives.rs` — Shared color, transform, oval, halo, eye, sparkle, and text helpers
  - `scene_helpers.rs` — Shared sky gradient, sun glow, clouds, hills, and ambient motion helpers
  - `owl.rs`, `cat.rs`, `frog.rs`, `bunny.rs`, `dog.rs` — Self-contained avatar art, perch, break scene, and icon for each companion
- `src/overlay/` — Floating click-through blink panel, multi-monitor break panels, and shared overlay chrome
  - `mod.rs` — Shared panel configuration, button builder, and active-screen lookup
  - `chrome.rs` — Blink pill badge, break card background, and circular countdown progress ring
  - `blink.rs` — Floating click-through blink canvas and panel controller
  - `look_away.rs` — Full-screen multi-display look-away canvas, rotating tips, and panel controller
- `src/app/` — macOS app delegate, menu bar UI, and system integration
  - `mod.rs` — `AppDelegate`, timer tick loop, and action handlers
  - `menu.rs` — Menu bar construction and live status/icon refresh
  - `platform.rs` — `CGEventSource` idle polling, chime playback, research alert, and settings folder launcher
- `scripts/bundle_app.sh` — Packages `target/release/LookAway.app` with `LSUIElement = true`

---

## License

Licensed under the [MIT License](LICENSE).

# Monochrome Tray for COSMIC

A system tray for the COSMIC panel that redraws app icons in shades of your theme's colours, so they
match the rest of the panel. It's a fork of the tray in
[pop-os/cosmic-applets](https://github.com/pop-os/cosmic-applets), and installs next to it: your other applets aren't affected.

![The same tray icons before and after](docs/monochrome-tray.png)

## Install

You need a COSMIC desktop with `cosmic-applets` installed.

**Packages:** download the `.deb` or `.rpm` from the
[releases page](https://github.com/Shtaiven/cosmic-ext-applet-monochrome-tray/releases), then run one of:

```bash
sudo apt install ./cosmic-ext-applet-monochrome-tray_*.deb
sudo dnf install ./cosmic-ext-applet-monochrome-tray-*.rpm
```

**From source:** you need [Rust](https://rustup.rs), [just](https://just.systems), `pkg-config` and
the development files for xkbcommon, Wayland, EGL and D-Bus. On Ubuntu and Pop!_OS:

```bash
sudo apt install just pkg-config libxkbcommon-dev libwayland-dev libegl-dev libdbus-1-dev
git clone https://github.com/Shtaiven/cosmic-ext-applet-monochrome-tray.git
cd cosmic-ext-applet-monochrome-tray
just build
sudo just install       # sudo just uninstall removes it again
```

Then open Settings → Desktop → Panel → Configure panel applets, add **Monochrome Tray** and remove
**Notifications Tray**.

## Options

Right-click any tray icon and choose **Monochrome Tray Settings...** at the bottom of its menu.
Changes apply immediately. **Custom** opens a color picker.

You can also edit the config files. Each option is a file in
`~/.config/cosmic/io.github.shtaiven.CosmicExtAppletMonochromeTray/v1/`.

| File          | Values                                                     | Default      |
| ------------- | ---------------------------------------------------------- | ------------ |
| `monochrome`  | `true`, `false` (original icons)                           | `true`       |
| `normalize`   | `true`, `false`                                            | `false`      |
| `icon_color`  | `Foreground`, `Accent`, `Custom(230, 220, 200)`            | `Foreground` |
| `badge_color` | `Original`, `Accent`, `Custom(234, 105, 98)`, `SameAsIcon` | `Accent`     |

For example, to keep the app's own colour for notification badges:

```bash
cd ~/.config/cosmic/io.github.shtaiven.CosmicExtAppletMonochromeTray/v1
echo 'Original' > badge_color
```

`normalize` stretches each icon's shades, so its darkest part becomes transparent and its brightest
part solid. To go back to a default, write the default value: deleting a file only takes effect after
the applet restarts.

## Known limitations

- Dark icons are faint unless `normalize` is on, because darker shades are drawn more transparent.
- Badges are recognised by shape: a compact, coloured spot in a corner of the icon.

## Building packages

`just deb` needs [cargo-deb](https://crates.io/crates/cargo-deb), and `just rpm` needs
[cargo-generate-rpm](https://crates.io/crates/cargo-generate-rpm). Packages only run on systems with
the same or a newer glibc than the one they were built on. Pushing a tag such as
`v0.1.0` builds both on Ubuntu 24.04 and publishes them as a release.

## License

GPL-3.0-only, like the original. The tray itself is by System76.

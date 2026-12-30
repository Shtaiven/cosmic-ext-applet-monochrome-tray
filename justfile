name := 'cosmic-ext-applet-monochrome-tray'
id := 'io.github.shtaiven.CosmicExtAppletMonochromeTray'
rootdir := ''
prefix := '/usr'
bin := rootdir + prefix / 'bin' / name
desktop := rootdir + prefix / 'share/applications' / id + '.desktop'
icon := rootdir + prefix / 'share/icons/hicolor/scalable/apps' / id + '.svg'

default: build

build:
    cargo build --release --locked

# Install the built applet, e.g. `sudo just install` or `just prefix=~/.local install`
install:
    install -Dm0755 target/release/{{ name }} {{ bin }}
    install -Dm0644 data/{{ id }}.desktop {{ desktop }}
    install -Dm0644 data/{{ id }}.svg {{ icon }}

uninstall:
    rm -f {{ bin }} {{ desktop }} {{ icon }}

# Needs cargo-deb
deb: build
    cargo deb --no-build --locked

# Needs cargo-generate-rpm
rpm: build
    cargo generate-rpm

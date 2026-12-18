linux_pkg := 'cosmic-ext-applet-moon'
linux_dir := 'moon-cosmic'
win_pkg := 'moon-windows'
appid := 'io.github.gavril_amarant.cosmic-ext-applet-moon'
icon_src := 'assets/icons/moon-6.png'

# Default recipe when running `just`
default: deb

# Compile the Linux release binary (moon-cosmic)
build:
    cargo build --release -p {{linux_pkg}}

# Build the .deb package (outputs to target/debian/)
deb: build
    cargo deb -p {{linux_pkg}} --no-build

# Build the .rpm package (outputs to target/generate-rpm/)
rpm: build
    cargo generate-rpm -p {{linux_dir}}

# Cross-compile the Windows .exe (moon-windows)
exe:
    cargo build --release --target x86_64-pc-windows-gnu -p {{win_pkg}}

# Build all packages (.deb, .rpm, .exe)
package-all: deb rpm exe

# Install Linux applet locally for the current user
install: build
    install -Dm0755 target/release/{{linux_pkg}} ~/.local/bin/{{linux_pkg}}
    install -Dm0644 assets/{{appid}}.desktop ~/.local/share/applications/{{appid}}.desktop
    install -Dm0644 {{icon_src}} ~/.local/share/icons/hicolor/128x128/apps/{{appid}}.png
    sed -i "s|^Exec=.*|Exec=$HOME/.local/bin/{{linux_pkg}}|" ~/.local/share/applications/{{appid}}.desktop
    -gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor 2>/dev/null || true

# Uninstall local user files
uninstall:
    rm -f ~/.local/bin/{{linux_pkg}}
    rm -f ~/.local/share/applications/{{appid}}.desktop
    rm -f ~/.local/share/icons/hicolor/128x128/apps/{{appid}}.png
    -gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor 2>/dev/null || true

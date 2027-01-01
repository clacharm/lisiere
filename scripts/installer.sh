#!/usr/bin/env bash
# Installe Lisière pour la personne qui le lance. Usage : scripts/installer.sh
# Mac : /Applications/Lisière.app. Linux : ~/.local/bin/lisiere et une entrée dans le menu.
set -euo pipefail
cd -P "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"

# Bibliothèques demandées par Bevy sous Linux : le dire avant plusieurs minutes de compilation.
bibliotheques() {
  local module manque=""
  if command -v pkg-config > /dev/null && command -v c++ > /dev/null; then
    for module in x11 alsa libudev wayland-client xkbcommon; do
      pkg-config --exists "$module" || manque="$manque $module"
    done
  else
    manque=" compilateur C++ ou pkg-config"
  fi
  [ -n "$manque" ] || return 0
  echo "Il manque :$manque. À installer d'abord :" >&2
  echo "  Fedora : sudo dnf install gcc-c++ pkgconf-pkg-config libX11-devel alsa-lib-devel systemd-devel wayland-devel libxkbcommon-devel" >&2
  echo "  Ubuntu : sudo apt install g++ pkg-config libx11-dev libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev" >&2
  return 1
}
if [ "$(uname -s)" = Linux ]; then bibliotheques; fi

id=io.github.clacharm.lisiere
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
# PROGRAMME : jeu déjà compilé, pour scripts/paquet.sh.
programme="${PROGRAMME:-target/release/lisiere}"
if [ -z "${PROGRAMME:-}" ]; then
  cargo build --release --locked -p lisiere -p lisiere-tool
  target/release/lisiere-tool verifier data
fi

mac() {
  local app="${DESTINATION:-/Applications}/Lisière.app" work new icons size
  # Ne jamais remplacer une autre application du même nom.
  if [ -e "$app" ] && [ "$(defaults read "$app/Contents/Info" CFBundleIdentifier 2>/dev/null)" != "$id" ]; then
    echo "$app existe déjà et n'est pas ce jeu : rien n'a été installé." >&2
    exit 1
  fi
  work=$(mktemp -d)
  new="$work/Lisière.app"
  icons="$work/lisiere.iconset"
  mkdir -p "$new/Contents/MacOS" "$new/Contents/Resources" "$icons"
  cp "$programme" "$new/Contents/MacOS/lisiere"
  cp -R data "$new/Contents/Resources/data"
  cp LICENSE "$new/Contents/Resources/LICENSE"
  for size in 16 32 128 256 512; do
    sips -z $size $size packaging/icon.png --out "$icons/icon_${size}x${size}.png" > /dev/null
    sips -z $((size * 2)) $((size * 2)) packaging/icon.png --out "$icons/icon_${size}x${size}@2x.png" > /dev/null
  done
  iconutil -c icns "$icons" -o "$new/Contents/Resources/lisiere.icns"
  cat > "$new/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Lisière</string>
  <key>CFBundleDisplayName</key><string>Lisière</string>
  <key>CFBundleIdentifier</key><string>$id</string>
  <key>CFBundleExecutable</key><string>lisiere</string>
  <key>CFBundleIconFile</key><string>lisiere</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleDevelopmentRegion</key><string>fr</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.strategy-games</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
  plutil -lint "$new/Contents/Info.plist" > /dev/null
  # Signature locale : suffisante sur ce Mac, pas pour distribuer l'application.
  codesign --force --sign - "$new"
  # L'ancienne version ne part qu'une fois la nouvelle prête.
  if [ -e "$app" ]; then mv "$app" "$work/ancienne.app"; fi
  ditto "$new" "$app"
  rm -r "$work"
  echo "Lisière $version installée : $app"
}

linux() {
  local home="${DESTINATION:-$HOME/.local}" size
  install -Dm755 "$programme" "$home/bin/lisiere"
  # Tailles déclarées par le thème hicolor : une icône rangée ailleurs, en 1024 par exemple, est ignorée.
  for size in 256 512; do
    install -Dm644 "packaging/icon-$size.png" "$home/share/icons/hicolor/${size}x${size}/apps/lisiere.png"
  done
  rm -f "$home/share/icons/hicolor/1024x1024/apps/lisiere.png"
  # Seulement les données du jeu : les parties sauvegardées sont dans le dossier voisin.
  mkdir -p "$home/share/lisiere-data"
  if [ -d "$home/share/lisiere-data/data" ]; then rm -r "$home/share/lisiere-data/data"; fi
  cp -R data "$home/share/lisiere-data/data"
  mkdir -p "$home/share/applications"
  cat > "$home/share/applications/$id.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Lisière
Comment=Jeu de plateau tactique au tour par tour
Exec="$home/bin/lisiere"
Icon=lisiere
StartupWMClass=$id
Categories=Game;StrategyGame;
DESKTOP
  echo "Lisière $version installée : $home/bin/lisiere"
}

case "$(uname -s)" in
  Darwin) mac ;;
  Linux) linux ;;
  *) echo "Système non prévu : lancer « cargo run --release »." >&2; exit 1 ;;
esac

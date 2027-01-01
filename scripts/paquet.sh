#!/usr/bin/env bash
# Fabrique le paquet à télécharger pour ce système, dans dist/. Usage : scripts/paquet.sh
# Mac : Lisiere-mac.zip (puces Apple et Intel). Windows : Lisiere-windows.zip. Linux : Lisiere-linux.tar.gz.
# Lancé par .github/workflows/release.yml ; les paquets ne sont pas signés par un éditeur reconnu.
set -euo pipefail
cd -P "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
mkdir -p dist
if [ -n "$(ls dist)" ]; then echo "dist/ n'est pas vide : rien n'a été fabriqué." >&2; exit 1; fi

# Le dossier que l'on décompresse : le jeu, ses données, les licences et un mode d'emploi.
dossier() {
  mkdir -p dist/Lisiere
  cp "$1" dist/Lisiere/
  cp -R data dist/Lisiere/data
  papiers dist/Lisiere
}

papiers() {
  cp LICENSE "$1/LICENSE.txt"
  cp packaging/LISEZMOI-README.txt "$1/"
  python3 scripts/licences.py > "$1/THIRD-PARTY-LICENSES.txt"
}

case "$(uname -s)" in
  Darwin)
    export MACOSX_DEPLOYMENT_TARGET=11.0
    for puce in aarch64 x86_64; do
      rustup target add "$puce-apple-darwin"
      cargo build --release --locked -p lisiere --target "$puce-apple-darwin"
    done
    mkdir -p target/universel
    lipo -create -output target/universel/lisiere target/{aarch64,x86_64}-apple-darwin/release/lisiere
    mkdir dist/Lisiere
    PROGRAMME=target/universel/lisiere DESTINATION="$PWD/dist/Lisiere" scripts/installer.sh
    papiers dist/Lisiere
    ditto -c -k --keepParent dist/Lisiere dist/Lisiere-mac.zip
    ;;
  Linux)
    cargo build --release --locked -p lisiere
    dossier target/release/lisiere
    cp packaging/icon-256.png dist/Lisiere/lisiere.png
    strip dist/Lisiere/lisiere # noms de fonctions pour la mise au point : inutiles pour jouer
    tar -C dist -czf dist/Lisiere-linux.tar.gz Lisiere
    ;;
  MINGW* | MSYS*)
    # Sans cela, le jeu demanderait d'installer d'abord une bibliothèque de Visual C++.
    export RUSTFLAGS="-C target-feature=+crt-static"
    cargo build --release --locked -p lisiere
    dossier target/release/lisiere.exe
    (cd dist && 7z a -tzip Lisiere-windows.zip Lisiere > /dev/null)
    ;;
  *) echo "Système non prévu." >&2; exit 1 ;;
esac
ls -l dist

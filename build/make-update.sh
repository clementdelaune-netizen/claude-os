#!/bin/bash
# Fabrique un paquet de mise a jour de Claude OS (shell + scripts + reglages).
# Usage : build/make-update.sh CLAUDE_SHELL_BINAIRE "notes pour l'utilisateur"
# Sortie : out/update/claude-os-update.tar.gz et out/update/latest.txt (version = fichier VERSION)
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${1:?binaire claude-shell}"; NOTES="${2:-Les nouveautés seront visibles au prochain démarrage.}"
VER=$(cat "$HERE/VERSION")
O="$HERE/out/update"; S=$(mktemp -d); F="$S/files"
trap 'rm -rf "$S"' EXIT
install -Dm755 "$BIN" "$F/usr/bin/claude-shell"
for f in claude-lock rustyfiles-launch claude-install claude-live-welcome claude-session claude-greeter claude-update claude-capture claude-install-deb; do install -Dm755 "$HERE/config/system/$f" "$F/usr/bin/$f"; done
install -Dm644 "$HERE/config/system/claude-update.service" "$F/etc/systemd/system/claude-update.service"
install -Dm644 "$HERE/config/system/claude-update.timer" "$F/etc/systemd/system/claude-update.timer"
install -Dm644 "$HERE/config/system/50-claude-os.rules" "$F/etc/polkit-1/rules.d/50-claude-os.rules"
install -Dm644 "$HERE/config/mako/config" "$F/etc/xdg/mako/config"
mkdir -p "$F/etc/xdg/labwc" "$F/usr/share/themes" "$F/usr/share/claude-os/wallpapers"
cp "$HERE"/config/labwc/* "$F/etc/xdg/labwc/"
cp -r "$HERE/config/labwc-theme/Claude" "$F/usr/share/themes/"
cp "$HERE"/assets/wallpapers/*.svg "$F/usr/share/claude-os/wallpapers/"
install -Dm644 "$HERE/assets/logo.svg" "$F/usr/share/claude-os/logo.svg"
install -Dm644 "$HERE/config/system/gtkgreet.css" "$F/etc/greetd/gtkgreet.css"
install -Dm644 "$HERE/config/system/90-claude-wifi.conf" "$F/etc/NetworkManager/conf.d/90-claude-wifi.conf"
install -Dm644 "$HERE/config/system/rustyfiles.desktop" "$F/usr/local/share/applications/rustyfiles.desktop"
install -Dm644 "$HERE/config/system/claude-capture.desktop" "$F/usr/local/share/applications/claude-capture.desktop"
install -Dm644 "$HERE/config/system/claude-install-deb.desktop" "$F/usr/local/share/applications/claude-install-deb.desktop"
install -Dm644 "$HERE/config/system/mimeapps.list" "$F/etc/xdg/mimeapps.list"
install -Dm755 "$HERE/config/system/libexec/install-deb" "$F/usr/libexec/claude-os/install-deb"
install -Dm440 "$HERE/config/system/91-claude-install-deb" "$F/etc/sudoers.d/91-claude-install-deb"
install -Dm644 "$HERE/config/system/90-claude-os.gschema.override" "$F/usr/share/glib-2.0/schemas/90-claude-os.gschema.override"
install -Dm644 "$HERE/config/system/gtk-settings.ini" "$F/etc/gtk-4.0/settings.ini"
install -Dm644 "$HERE/config/system/gtk-settings.ini" "$F/etc/gtk-3.0/settings.ini"
for f in config.ini style.css layout.ui; do install -Dm644 "$HERE/config/gtklock/$f" "$F/usr/share/claude-os/gtklock/$f"; done
mkdir -p "$F/usr/share/locale/fr/LC_MESSAGES"; python3 "$HERE/build/po2mo.py" "$HERE/config/gtklock/fr.po" "$F/usr/share/locale/fr/LC_MESSAGES/gtklock.mo"
# paquets .deb à installer (dossier out/update-debs, optionnel)
if ls "$HERE"/out/update-debs/*.deb >/dev/null 2>&1; then mkdir -p "$S/debs"; cp "$HERE"/out/update-debs/*.deb "$S/debs/"; fi
printf '%s\n' "$NOTES" > "$S/notes.txt"
cat > "$S/install.sh" <<'INS'
#!/bin/sh
# installe les fichiers de la mise a jour ($1 = dossier extrait)
set -e
if ls "$1"/debs/*.deb >/dev/null 2>&1; then dpkg -i "$1"/debs/*.deb || echo "attention : paquets .deb pas installes"; fi
cp -a --remove-destination "$1/files/." /
systemctl daemon-reload || true
systemctl reload NetworkManager >/dev/null 2>&1 || true
update-desktop-database /usr/local/share/applications >/dev/null 2>&1 || true
glib-compile-schemas /usr/share/glib-2.0/schemas >/dev/null 2>&1 || true
systemctl enable claude-update.timer >/dev/null 2>&1 || true
INS
mkdir -p "$O"
tar -C "$S" -czf "$O/claude-os-update.tar.gz" files install.sh notes.txt $(cd "$S" && ls -d debs 2>/dev/null)
printf '%s\n%s\n' "$VER" "$(sha256sum "$O/claude-os-update.tar.gz" | cut -d' ' -f1)" > "$O/latest.txt"
echo "mise a jour $VER prete :"; ls -la "$O"

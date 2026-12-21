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
for f in claude-lock rustyfiles-launch claude-install claude-live-welcome claude-session claude-greeter claude-update; do install -Dm755 "$HERE/config/system/$f" "$F/usr/bin/$f"; done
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
printf '%s\n' "$NOTES" > "$S/notes.txt"
cat > "$S/install.sh" <<'INS'
#!/bin/sh
# installe les fichiers de la mise a jour ($1 = dossier extrait)
set -e
cp -a "$1/files/." /
systemctl daemon-reload || true
systemctl enable claude-update.timer >/dev/null 2>&1 || true
INS
mkdir -p "$O"
tar -C "$S" -czf "$O/claude-os-update.tar.gz" files install.sh notes.txt
printf '%s\n%s\n' "$VER" "$(sha256sum "$O/claude-os-update.tar.gz" | cut -d' ' -f1)" > "$O/latest.txt"
echo "mise a jour $VER prete :"; ls -la "$O"

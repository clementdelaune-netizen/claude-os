#!/bin/bash
# Fabrique le système de fichiers de Claude OS (Ubuntu 26.04 minimal + bureau Claude).
# Usage : build/rootfs.sh WORKDIR  (doit tourner en root ; utilise build/chroot.sh)
# Entrées attendues dans WORKDIR/debs : claude-shell (binaire), rustyfiles_*.deb
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
W="$(readlink -f "${1:?WORKDIR}")"
R="$W/rootfs"
MIRROR="${MIRROR:-http://archive.ubuntu.com/ubuntu}"
CH="$HERE/build/chroot.sh"

cleanup() { for d in dev/pts dev sys proc; do umount -lf "$R/$d" 2>/dev/null || true; done; }
trap cleanup EXIT

if [ ! -f "$R/.debootstrap-done" ]; then
  rm -rf "$R"
  [ -e /usr/share/debootstrap/scripts/resolute ] || ln -sf gutsy /usr/share/debootstrap/scripts/resolute
  debootstrap --variant=minbase --components=main,universe,restricted,multiverse resolute "$R" "$MIRROR"
  touch "$R/.debootstrap-done"
fi

cat > "$R/etc/apt/sources.list" <<SRC
deb http://archive.ubuntu.com/ubuntu resolute main universe restricted multiverse
deb http://archive.ubuntu.com/ubuntu resolute-updates main universe restricted multiverse
deb http://security.ubuntu.com/ubuntu resolute-security main universe restricted multiverse
SRC
# pas de démarrage de services pendant la construction
printf '#!/bin/sh\nexit 101\n' > "$R/usr/sbin/policy-rc.d"; chmod +x "$R/usr/sbin/policy-rc.d"
echo claude-os > "$R/etc/hostname"
printf '127.0.0.1 localhost\n127.0.1.1 claude-os\n' > "$R/etc/hosts"

# Langue et clavier avant l'installation des paquets
cat > "$R/etc/default/keyboard" <<KB
XKBMODEL="pc105"
XKBLAYOUT="fr"
XKBVARIANT=""
XKBOPTIONS=""
BACKSPACE="guess"
KB
ln -sf /usr/share/zoneinfo/Europe/Paris "$R/etc/localtime"; echo Europe/Paris > "$R/etc/timezone"

PKGS=$(grep -v '^\s*#' "$HERE/build/packages.list" | grep -v '^\s*$' | tr '\n' ' ')
"$CH" "$R" bash -c "export DEBIAN_FRONTEND=noninteractive; apt-get update -qq && apt-get -y -q dist-upgrade && apt-get install -y -q --no-install-recommends $PKGS"

# rustyfiles
if ls "$W"/debs/rustyfiles_*.deb >/dev/null 2>&1; then
  cp "$W"/debs/rustyfiles_*.deb "$R/tmp/"
  "$CH" "$R" bash -c 'DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends /tmp/rustyfiles_*.deb && rm -f /tmp/rustyfiles_*.deb'
else
  echo "ATTENTION : rustyfiles absent de $W/debs" >&2
fi

# Fichiers de Claude OS
install -Dm755 "$W/debs/claude-shell" "$R/usr/bin/claude-shell"
for f in claude-lock rustyfiles-launch claude-install claude-live-welcome claude-session claude-greeter claude-capture claude-install-deb; do install -Dm755 "$HERE/config/system/$f" "$R/usr/bin/$f"; done
install -Dm755 "$HERE/packaging/chrome-setup/claude-chrome-setup" "$R/usr/bin/claude-chrome-setup"
install -Dm755 "$HERE/packaging/chrome-setup/chrome-install" "$R/usr/libexec/claude-os/chrome-install"
install -Dm644 "$HERE/packaging/chrome-setup/claude-chrome-setup.service" "$R/etc/systemd/system/claude-chrome-setup.service"
install -Dm644 "$HERE/packaging/chrome-setup/50-claude-chrome.rules" "$R/etc/polkit-1/rules.d/50-claude-chrome.rules"
install -Dm644 "$HERE/config/system/50-claude-os.rules" "$R/etc/polkit-1/rules.d/50-claude-os.rules"
# mises a jour automatiques de Claude OS
install -Dm755 "$HERE/config/system/claude-update" "$R/usr/bin/claude-update"
install -Dm644 "$HERE/config/system/claude-update.service" "$R/etc/systemd/system/claude-update.service"
install -Dm644 "$HERE/config/system/claude-update.timer" "$R/etc/systemd/system/claude-update.timer"
mkdir -p "$R/etc/claude-os"; cat "$HERE/VERSION" > "$R/etc/claude-os/version"
install -Dm644 "$HERE/assets/logo.svg" "$R/usr/share/claude-os/logo.svg"
install -Dm644 "$HERE/assets/wallpaper.png" "$R/usr/share/claude-os/wallpaper.png"
install -Dm644 "$HERE/assets/startup.wav" "$R/usr/share/claude-os/startup.wav"
mkdir -p "$R/usr/share/claude-os/wallpapers"; cp "$HERE"/assets/wallpapers/*.svg "$R/usr/share/claude-os/wallpapers/"
cp "$HERE/assets/wallpaper.png" "$R/usr/share/claude-os/wallpapers/claude-os.png"
install -Dm644 "$HERE/config/mako/config" "$R/etc/xdg/mako/config"
install -Dm644 "$HERE/config/mako/config" "$R/etc/skel/.config/mako/config"
install -Dm644 "$HERE/config/system/greetd.service.d/10-claude.conf" "$R/etc/systemd/system/greetd.service.d/10-claude.conf"
install -Dm644 "$HERE/config/system/claude-settings.desktop" "$R/usr/local/share/applications/claude-settings.desktop"
# écran de démarrage animé : thème « spinner » avec le logo Claude OS
if [ -d "$R/usr/share/plymouth/themes/spinner" ]; then
  rm -rf "$R/usr/share/plymouth/themes/claude-os"; cp -r "$R/usr/share/plymouth/themes/spinner" "$R/usr/share/plymouth/themes/claude-os"
  install -m644 "$HERE/assets/splash.png" "$R/usr/share/plymouth/themes/claude-os/watermark.png"
  sed -i "s/^Name=.*/Name=Claude OS/; s#^ImageDir=.*#ImageDir=/usr/share/plymouth/themes/claude-os#; s/^WatermarkVerticalAlignment=.*/WatermarkVerticalAlignment=.45/" "$R/usr/share/plymouth/themes/claude-os/spinner.plymouth"
  mv "$R/usr/share/plymouth/themes/claude-os/spinner.plymouth" "$R/usr/share/plymouth/themes/claude-os/claude-os.plymouth"
  grep -q "^WatermarkVerticalAlignment" "$R/usr/share/plymouth/themes/claude-os/claude-os.plymouth" || sed -i "/^\[two-step\]/a WatermarkVerticalAlignment=.45" "$R/usr/share/plymouth/themes/claude-os/claude-os.plymouth"
  "$CH" "$R" bash -c 'plymouth-set-default-theme claude-os || update-alternatives --install /usr/share/plymouth/themes/default.plymouth default.plymouth /usr/share/plymouth/themes/claude-os/claude-os.plymouth 200'
fi
mkdir -p "$R/etc/xdg/labwc" "$R/usr/share/themes"
cp "$HERE"/config/labwc/* "$R/etc/xdg/labwc/"
cp -r "$HERE/config/labwc-theme/Claude" "$R/usr/share/themes/"
install -Dm644 "$HERE/config/system/greetd.toml" "$R/etc/greetd/config.toml"
install -Dm644 "$HERE/config/system/gtkgreet.css" "$R/etc/greetd/gtkgreet.css"
install -Dm644 "$HERE/config/system/90-claude-wifi.conf" "$R/etc/NetworkManager/conf.d/90-claude-wifi.conf"
for f in config.ini style.css layout.ui; do install -Dm644 "$HERE/config/gtklock/$f" "$R/usr/share/claude-os/gtklock/$f"; done
mkdir -p "$R/usr/share/locale/fr/LC_MESSAGES"; python3 "$HERE/build/po2mo.py" "$HERE/config/gtklock/fr.po" "$R/usr/share/locale/fr/LC_MESSAGES/gtklock.mo"
install -Dm644 "$HERE/config/system/labwc-portals.conf" "$R/etc/xdg/xdg-desktop-portal/labwc-portals.conf"
install -Dm644 "$HERE/config/system/zram-generator.conf" "$R/etc/systemd/zram-generator.conf"
install -Dm644 "$HERE/config/system/gtk-settings.ini" "$R/etc/gtk-4.0/settings.ini"
install -Dm644 "$HERE/config/system/gtk-settings.ini" "$R/etc/gtk-3.0/settings.ini"
A="$R/usr/local/share/applications"; mkdir -p "$A"
install -m644 "$HERE/config/system/rustyfiles.desktop" "$HERE/config/system/foot.desktop" "$HERE/config/system/install-claude-os.desktop" "$HERE/config/system/claude-capture.desktop" "$HERE/config/system/claude-install-deb.desktop" "$A/"
install -Dm644 "$HERE/config/system/mimeapps.list" "$R/etc/xdg/mimeapps.list"
install -Dm755 "$HERE/config/system/libexec/install-deb" "$R/usr/libexec/claude-os/install-deb"
install -Dm440 "$HERE/config/system/91-claude-install-deb" "$R/etc/sudoers.d/91-claude-install-deb"
install -Dm644 "$HERE/config/system/90-claude-os.gschema.override" "$R/usr/share/glib-2.0/schemas/90-claude-os.gschema.override"
# applis techniques masquées du menu
for id in blueman-adapters blueman-manager-applet cups system-config-printer-applet libreoffice-xsltfilter libreoffice-startcenter footclient foot-server org.codeberg.dnkl.footclient org.codeberg.dnkl.foot-server org.codeberg.dnkl.foot calamares calamares-install-debian xdg-desktop-portal-gtk nm-applet directlook vkcube vkcubepp vkcube-wayland lxpolkit org.kde.kdeconnect.sms org.kde.kdeconnect.handler org.kde.kdeconnect.daemon org.kde.kdeconnect.nonplasma org.kde.kdeconnect-settings gnome-software-local-file-packagekit org.gnome.Software.local-file display-im6.q16 bleachbit-root zathura org.pwmt.zathura; do
  printf '[Desktop Entry]\nType=Application\nName=%s\nExec=true\nNoDisplay=true\n' "$id" > "$A/$id.desktop"
done
# Installateur
mkdir -p "$R/etc/calamares"; cp -r "$HERE"/config/calamares/* "$R/etc/calamares/"
# Session live
printf 'export USERNAME="claude"\nexport USERFULLNAME="Claude OS"\nexport HOST="claude-os"\nexport BUILD_SYSTEM="Ubuntu"\n' > "$R/etc/casper.conf"

"$CH" "$R" bash -c '
set -e
sed -i "s/^# *fr_FR.UTF-8/fr_FR.UTF-8/" /etc/locale.gen; grep -q "^fr_FR.UTF-8" /etc/locale.gen || echo "fr_FR.UTF-8 UTF-8" >> /etc/locale.gen
locale-gen >/dev/null
printf "LANG=fr_FR.UTF-8\nLANGUAGE=fr_FR:fr\n" > /etc/default/locale
printf "KEYMAP=fr\n" > /etc/vconsole.conf
getent group _greetd >/dev/null || true
id _greetd >/dev/null 2>&1 || id greeter >/dev/null 2>&1 || useradd -r -M -s /usr/sbin/nologin -G video _greetd
sed -i "s/^user = \"_greetd\"/user = \"$(id -un _greetd 2>/dev/null || echo greeter)\"/" /etc/greetd/config.toml
systemctl enable greetd.service NetworkManager.service claude-chrome-setup.service systemd-timesyncd.service >/dev/null 2>&1 || true
systemctl set-default graphical.target
systemctl mask motd-news.timer >/dev/null 2>&1 || true
# ecran de connexion (cage) : acces a l ecran et au clavier
usermod -aG video,render,input "$(id -un _greetd 2>/dev/null || echo greeter)" 2>/dev/null || true
# demarrage plus rapide : pas d attente du reseau
systemctl mask NetworkManager-wait-online.service systemd-networkd-wait-online.service >/dev/null 2>&1 || true
systemctl enable ufw.service power-profiles-daemon.service claude-update.timer >/dev/null 2>&1 || true
glib-compile-schemas /usr/share/glib-2.0/schemas >/dev/null 2>&1 || true
printf "APT::Periodic::Update-Package-Lists \"1\";\nAPT::Periodic::Unattended-Upgrade \"1\";\n" > /etc/apt/apt.conf.d/20auto-upgrades
# réseau : NetworkManager gère tout
mkdir -p /etc/NetworkManager/conf.d; printf "[keyfile]\nunmanaged-devices=none\n" > /etc/NetworkManager/conf.d/10-claude.conf
update-initramfs -u -k all
apt-get clean; rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*
'
rm -f "$R/usr/sbin/policy-rc.d"
# pas le DNS de la machine de construction : NetworkManager gère ce fichier
rm -f "$R/etc/resolv.conf"; ln -s ../run/NetworkManager/resolv.conf "$R/etc/resolv.conf"
: > "$R/etc/machine-id"; rm -f "$R/var/lib/dbus/machine-id"
echo "rootfs prêt : $R"

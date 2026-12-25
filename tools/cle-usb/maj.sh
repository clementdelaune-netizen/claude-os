#!/bin/sh
# Mise à jour de Claude OS depuis une clé USB, puis test du Wi-Fi.
# À lancer dans le Terminal :  sudo sh /mnt/maj.sh   (après : sudo mount /dev/sda1 /mnt)
D=$(cd "$(dirname "$0")" && pwd)
LOG="$D/diagnostic-wifi.txt"
vert() { printf '\033[1;32m%s\033[0m\n' "$*"; }
rouge() { printf '\033[1;31m%s\033[0m\n' "$*"; }
if [ "$(id -u)" != 0 ]; then rouge "Tape plutôt : sudo sh $0"; exit 1; fi
echo "=== Claude OS : mise à jour depuis la clé ==="
VER=$(sed -n 1p "$D/latest.txt"); SUM=$(sed -n 2p "$D/latest.txt")
if [ "$(sha256sum "$D/claude-os-update.tar.gz" | cut -d' ' -f1)" != "$SUM" ]; then
  rouge "Le fichier de mise à jour sur la clé est abîmé. Recopie-le sur la clé et recommence."; exit 1
fi
T=$(mktemp -d); tar -xzf "$D/claude-os-update.tar.gz" -C "$T" && sh "$T/install.sh" "$T" || { rouge "La mise à jour a échoué : envoie une photo à Claude."; exit 1; }
mkdir -p /etc/claude-os; echo "$VER" > /etc/claude-os/version; rm -rf "$T"
vert "Mise à jour $VER installée."
echo
echo "=== Test du Wi-Fi ==="
{
  echo "### $(date)"; echo "### version $VER"
  echo "### carte Wi-Fi"; lspci -nn 2>/dev/null | grep -i -E "network|wireless"; lsusb 2>/dev/null | grep -i -E "wlan|wireless|802.11|realtek"
  lsmod | grep -i -E "rtl|8723|brcm|iwl|ath|mt7" ; echo "### nmcli"; nmcli general; nmcli -f all dev 2>&1 | head -40; nmcli connection show
  echo "### dmesg wifi"; dmesg | grep -i -E "rtl|8723|wlan|firmware|sdio|brcm" | tail -40
} > "$LOG" 2>&1
nmcli radio wifi on >/dev/null 2>&1; sleep 3
nmcli -f SSID,SIGNAL,SECURITY dev wifi list --rescan yes 2>/dev/null | tee -a "$LOG"
echo
printf "Nom de ton Wi-Fi (exactement comme dans la liste) : "; read -r SSID
printf "Mot de passe du Wi-Fi : "; stty -echo 2>/dev/null; read -r PASS; stty echo 2>/dev/null; echo
echo "(mot de passe tapé : ${#PASS} caractères)"
echo "### essai de connexion a '$SSID' (mot de passe de ${#PASS} caracteres)" >> "$LOG"
nmcli connection delete id "$SSID" >/dev/null 2>&1
if nmcli --wait 60 dev wifi connect "$SSID" password "$PASS" >> "$LOG" 2>&1; then
  vert "CONNECTÉ AU WI-FI ! Claude OS a Internet."
  echo "### OK" >> "$LOG"
else
  rouge "La connexion a échoué."
  echo "### ECHEC" >> "$LOG"
fi
journalctl -b -u NetworkManager -u wpa_supplicant --no-pager 2>/dev/null | tail -150 >> "$LOG"
sync
echo
echo "Un fichier diagnostic-wifi.txt a été écrit sur la clé : envoie-le à Claude."

# Claude OS

Système léger qui ressemble un peu à Windows et à macOS, basé sur Ubuntu 26.04, pensé pour un petit mini PC (Intel Atom x5-Z8350, 4 Go de RAM, 64 Go eMMC).

- **Bureau** : `shell/` — barre des tâches, menu Démarrer, Paramètres, widgets… écrits en Rust (GTK4 + layer-shell), sur le compositeur labwc.
- **Construction** : `build/rootfs.sh` (système), `build/iso.sh` (image ISO démarrable BIOS + UEFI 64/32 bits).
- **Réglages système** : `config/` (labwc, notifications, connexion, installateur Calamares).
- **Guide d'utilisation** : `docs/GUIDE.md`.

## Construire
```bash
sudo bash build/rootfs.sh /chemin/travail      # crée le système (Ubuntu 26.04 + bureau Claude)
sudo bash build/iso.sh /chemin/travail /chemin/travail/claude-os.iso
```
Le binaire `claude-shell` (dossier `shell/`, `cargo build --release`) et le paquet rustyfiles doivent être placés dans `/chemin/travail/debs/` avant.

#!/bin/bash
# Fabrique claude-os.iso à partir de WORKDIR/rootfs.
# Démarre en BIOS, en UEFI 64 bits (shim signé : Secure Boot OK) et en UEFI 32 bits.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
W="$(readlink -f "${1:?WORKDIR}")"
OUT="${2:-$W/claude-os.iso}"
R="$W/rootfs"; I="$W/iso"
rm -rf "$I"; mkdir -p "$I/casper" "$I/boot/grub/fonts" "$I/EFI/boot" "$I/.disk"

KVER=$(ls "$R/boot" | sed -n 's/^vmlinuz-//p' | sort -V | tail -1)
cp "$R/boot/vmlinuz-$KVER" "$I/casper/vmlinuz"
cp "$R/boot/initrd.img-$KVER" "$I/casper/initrd"

echo "Claude OS 1.0 \"$(date +%Y-%m-%d)\" - amd64" > "$I/.disk/info"
touch "$I/.disk/base_installable" "$I/.disk/claude-os"
chroot "$R" dpkg-query -W --showformat='${Package} ${Version}\n' > "$I/casper/filesystem.manifest"
grep -E '^(calamares|casper)' "$I/casper/filesystem.manifest" | cut -d' ' -f1 > "$I/casper/filesystem.manifest-remove" || true

rm -f "$I/casper/filesystem.squashfs"
mksquashfs "$R" "$I/casper/filesystem.squashfs" -comp zstd -Xcompression-level 15 -b 1M -noappend -quiet \
  -wildcards -e 'proc/*' 'sys/*' 'dev/*' 'run/*' 'tmp/*' 'boot/grub' '.debootstrap-done' 'var/cache/apt/*.bin'
du -sx --block-size=1 "$R" | cut -f1 > "$I/casper/filesystem.size"

# GRUB
cp "$HERE/build/grub.cfg" "$I/boot/grub/grub.cfg"
cp /usr/share/grub/unicode.pf2 "$I/boot/grub/fonts/"
EMB="$W/grub-embedded.cfg"
printf 'search --no-floppy --set=root --file /.disk/claude-os\nconfigfile ($root)/boot/grub/grub.cfg\n' > "$EMB"
MODS="part_gpt part_msdos iso9660 fat ext2 search search_fs_file search_label linux normal configfile echo test all_video gfxterm font loadenv ls cat"

# BIOS
mkdir -p "$I/boot/grub/i386-pc"
cp /usr/lib/grub/i386-pc/*.mod /usr/lib/grub/i386-pc/*.lst "$I/boot/grub/i386-pc/"
grub-mkimage -O i386-pc-eltorito -p /boot/grub -c "$EMB" -o "$I/boot/grub/i386-pc/eltorito.img" biosdisk $MODS
cp /usr/lib/grub/i386-pc/boot_hybrid.img "$W/boot_hybrid.img"

# UEFI 64 bits : shim + grub signés d'Ubuntu (pris dans le système)
cp "$R/usr/lib/shim/shimx64.efi.signed.latest" "$I/EFI/boot/bootx64.efi"
cp "$R/usr/lib/shim/mmx64.efi" "$I/EFI/boot/mmx64.efi"
cp "$R/usr/lib/grub/x86_64-efi-signed/gcdx64.efi.signed" "$I/EFI/boot/grubx64.efi"
# UEFI 32 bits (mini PC Atom) : grub autonome
grub-mkstandalone -O i386-efi -o "$I/EFI/boot/bootia32.efi" --modules="$MODS" "boot/grub/grub.cfg=$EMB" "boot/grub/fonts/unicode.pf2=/usr/share/grub/unicode.pf2"

# partition EFI (El Torito + GPT)
EFIIMG="$W/efi.img"; rm -f "$EFIIMG"
mkfs.msdos -C "$EFIIMG" 16384 >/dev/null
mmd -i "$EFIIMG" ::/EFI ::/EFI/boot ::/boot ::/boot/grub
mcopy -i "$EFIIMG" "$I"/EFI/boot/* ::/EFI/boot/
mcopy -i "$EFIIMG" "$EMB" ::/boot/grub/grub.cfg

xorriso -as mkisofs -r -V "CLAUDE_OS" -o "$OUT" -J -joliet-long -l -iso-level 3 \
  -partition_offset 16 -partition_cyl_align off -iso_mbr_part_type a2a0d0eb-e5b9-3344-87c0-68b6b72699c7 --grub2-mbr "$W/boot_hybrid.img" --mbr-force-bootable \
  -append_partition 2 0xEF "$EFIIMG" -appended_part_as_gpt \
  -c boot.catalog \
  -b boot/grub/i386-pc/eltorito.img -no-emul-boot -boot-load-size 4 -boot-info-table --grub2-boot-info \
  -eltorito-alt-boot -e '--interval:appended_partition_2:all::' -no-emul-boot \
  "$I" 2>&1 | { grep -v "^xorriso : UPDATE" || true; } | tail -3
ls -la "$OUT"

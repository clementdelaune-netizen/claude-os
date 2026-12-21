@echo -off
echo "Claude OS : demarrage direct (sans GRUB)..."
fs0:
if exist \casper\vmlinuz then
  \casper\vmlinuz initrd=\casper\initrd boot=casper nokaslr
endif
fs1:
if exist \casper\vmlinuz then
  \casper\vmlinuz initrd=\casper\initrd boot=casper nokaslr
endif
fs2:
if exist \casper\vmlinuz then
  \casper\vmlinuz initrd=\casper\initrd boot=casper nokaslr
endif
fs3:
if exist \casper\vmlinuz then
  \casper\vmlinuz initrd=\casper\initrd boot=casper nokaslr
endif
echo "Echec : prends une photo de cet ecran pour Claude."

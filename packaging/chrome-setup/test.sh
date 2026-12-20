#!/bin/bash
# Tests de chrome-install : succès avec un faux paquet, échec réseau, fichier invalide.
set -u
D=$(mktemp -d); cd "$(dirname "$0")"
fail=0
mkdir -p $D/pkg/DEBIAN $D/pkg/usr/bin
printf 'Package: google-chrome-stable\nVersion: 1.0\nArchitecture: all\nMaintainer: test\nDescription: faux\n' > $D/pkg/DEBIAN/control
printf '#!/bin/sh\necho fake\n' > $D/pkg/usr/bin/google-chrome-stable; chmod +x $D/pkg/usr/bin/google-chrome-stable
dpkg-deb -b $D/pkg $D/fake.deb >/dev/null
echo "pas un deb" > $D/bad.deb
export STATUS_DIR=$D/run CACHE_DIR=$D/cache SKIP_NETWORK_WAIT=1
CHROME_URL=http://127.0.0.1:9/x.deb ./chrome-install; rc=$?
[ $rc = 1 ] && grep -q "^error Échec du téléchargement" $D/run/chrome-status && echo "PASS réseau absent" || { echo "FAIL réseau absent ($rc, $(cat $D/run/chrome-status))"; fail=1; }
CHROME_URL=file://$D/bad.deb ./chrome-install; rc=$?
[ $rc = 1 ] && grep -q "^error Fichier téléchargé invalide" $D/run/chrome-status && echo "PASS fichier invalide" || { echo "FAIL fichier invalide ($rc)"; fail=1; }
CHROME_URL=file://$D/fake.deb ./chrome-install; rc=$?
[ $rc = 0 ] && grep -qx done $D/run/chrome-status && command -v google-chrome-stable >/dev/null && echo "PASS installation" || { echo "FAIL installation ($rc, $(cat $D/run/chrome-status))"; fail=1; }
dpkg -r google-chrome-stable >/dev/null 2>&1
exit $fail

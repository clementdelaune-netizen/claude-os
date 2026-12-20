#!/bin/bash
# usage: chroot.sh ROOT cmd...
R=$1; shift
for d in proc sys dev dev/pts; do mountpoint -q $R/$d || mount --bind /$d $R/$d; done
rm -f $R/etc/resolv.conf; cp /etc/resolv.conf $R/etc/resolv.conf 2>/dev/null
exec chroot $R /usr/bin/env -i HOME=/root PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin LANG=C.UTF-8 http_proxy=$http_proxy https_proxy=$https_proxy HTTPS_PROXY=$HTTPS_PROXY HTTP_PROXY=$HTTP_PROXY SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt CARGO_HTTP_CAINFO=/etc/ssl/certs/ca-certificates.crt "$@"

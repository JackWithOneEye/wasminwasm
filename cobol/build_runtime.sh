#!/bin/sh
# Compiles the GnuCOBOL runtime (libcob) and GMP, which it needs, to WASM in cobol/deps.
set -e

GMP=gmp-6.3.0
GMP_SHA256=a3c2b80201b89e68616f4ad30bc66aee4927c3ce50e33929ca819d5c43538898
# Must match the version of cobc.
GNUCOBOL=gnucobol-3.2
GNUCOBOL_SHA256=3bb48af46ced4779facf41fdc2ee60e4ccb86eaa99d010b36685315df39c2ee2

cd "$(dirname "$0")"
stamp="deps/$GMP-$GNUCOBOL"
[ -f "$stamp" ] && exit

root=$PWD
prefix=$root/deps
rm -rf deps
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
printf '#!/bin/sh\nexec zig ar "$@"\n' >"$work/ar"
printf '#!/bin/sh\nexec zig ranlib "$@"\n' >"$work/ranlib"
chmod +x "$work/ar" "$work/ranlib"

fetch() {
	curl -fsSL --retry 3 "https://ftp.gnu.org/gnu/$1/$2.tar.xz" -o "$work/$2.tar.xz"
	echo "$3  $work/$2.tar.xz" | sha256sum -c -
	tar -C "$work" -xf "$work/$2.tar.xz"
}

configure() {
	./configure --quiet --host=wasm32-wasi --disable-shared --prefix="$prefix" \
		CC="$root/wasm-cc" AR="$work/ar" RANLIB="$work/ranlib" CFLAGS= "$@"
}

fetch gmp $GMP $GMP_SHA256
cd "$work/$GMP"
configure --disable-assembly
make -s -j4
make -s install

fetch gnucobol $GNUCOBOL $GNUCOBOL_SHA256
cd "$work/$GNUCOBOL"
# WASI has no file locks, so hide fcntl.
configure --without-db --without-curses --without-xml2 --without-json --disable-nls \
	CPPFLAGS="-I$prefix/include" LDFLAGS="-L$prefix/lib" ac_cv_func_fcntl=no
make -s -j4 -C libcob install
cp libcob.h "$prefix/include/"

touch "$root/$stamp"

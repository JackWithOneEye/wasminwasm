#!/bin/sh
set -e

mkdir -p ./wasm
# cp $(tinygo env TINYGOROOT)/targets/wasm_exec.js ./wasm/
# tinygo build -o ./wasm/go.wasm -target=wasm ./go/cmd/main.go
cp $(go env GOROOT)/lib/wasm/wasm_exec.js ./wasm/
GOOS=js GOARCH=wasm go build -o ./wasm/go.wasm ./go/cmd/main.go

cd zig
zig build-exe src/export.zig -target wasm32-freestanding -fno-entry -rdynamic -O ReleaseSmall --name zig
mv zig.wasm ../wasm/zig.wasm
cd ..

./cobol/build_runtime.sh
mkdir -p cobol/build
cobc -C -m -O -fno-trunc -fno-computed-goto -o cobol/build/characters.c cobol/src/characters.cob
./cobol/wasm-cc -mexec-model=reactor -s -o ./wasm/cobol.wasm \
	-I cobol/deps/include cobol/src/wasm.c cobol/build/characters.c \
	-L cobol/deps/lib -lcob -lgmp \
	-lwasi-emulated-signal -lwasi-emulated-process-clocks -lwasi-emulated-getpid -lwasi-emulated-mman \
	-Wl,--export=malloc -Wl,--export=free

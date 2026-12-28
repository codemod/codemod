#!/bin/sh
# Build the playground's module: `sh build.sh sandbox.wasm`, with `blood` on
# the PATH. Rust needs the target wasm32-wasip1, and QuickJS a WASI SDK
# (`WASI_SDK`), whose clang compiles it.
set -e
out=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "$(dirname "$0")"
sdk=${WASI_SDK:-/opt/wasi-sdk}
crate=$(cd ../../crates/engines/web && pwd)
(
  cd "$crate"
  export CC_wasm32_wasip1="$sdk/bin/clang" AR_wasm32_wasip1="$sdk/bin/llvm-ar"
  export CFLAGS_wasm32_wasip1="--sysroot=$sdk/share/wasi-sysroot"
  cargo build --release --target wasm32-wasip1
)
engines=${CARGO_TARGET_DIR:-$crate/target}/wasm32-wasip1/release/libcodemod_engines_web.a

# Blood writes for LLVM 23, which the linker has to know: Rust's own does from
# 1.99 on. `LINKER_TOOLCHAIN` names another toolchain, `WASM_LD` a linker.
if [ -z "$WASM_LD" ]; then
  host=$(rustc -vV | sed -n 's/^host: //p')
  root=$(rustc ${LINKER_TOOLCHAIN:++$LINKER_TOOLCHAIN} --print sysroot)
  WASM_LD=$root/lib/rustlib/$host/bin/gcc-ld/wasm-ld
fi

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT

# Blood brings stand-ins for some of the C library that do nothing: numbers
# read as 0, texts come out empty, and the clock stands still. QuickJS needs
# the real ones: the linker takes what it sees first.
libc=$sdk/share/wasi-sysroot/lib/wasm32-wasip1/libc.a
(cd "$work" && "$sdk/bin/llvm-ar" x "$libc" fma.o fmod.o snprintf.o strtod.o)
# The library's own `clock_gettime` is weak, so any other one wins.
cat > "$work/clock.c" <<EOF
#include <time.h>
int __clock_gettime(clockid_t clock, struct timespec *now);
int clock_gettime(clockid_t clock, struct timespec *now) { return __clock_gettime(clock, now); }
EOF
"$sdk/bin/clang" --target=wasm32-wasip1 "--sysroot=$sdk/share/wasi-sysroot" -Oz -c "$work/clock.c" -o "$work/clock.o"

# Links the engines and the C library, too. Blood links again when this script
# changes, so it says which engines it is for.
cat > "$work/ld.sh" <<EOF
#!/bin/sh
# $(cksum < "$engines")
exec "$WASM_LD" "$work"/*.o "\$@" --allow-undefined --strip-debug \\
  -z stack-size=4194304 -z muldefs "$engines" "$libc" \\
  "$sdk"/lib/clang/*/lib/wasip1/libclang_rt.builtins-wasm32.a
EOF
chmod +x "$work/ld.sh"
cd ..
BLOOD_WASM_LD=$work/ld.sh blood build playground --target wasm32-unknown-unknown --emit cdylib -o "$out"

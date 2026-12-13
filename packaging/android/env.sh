# Sourced by the Android build scripts: the NDK's clang as the linker and C compiler for
# Rust's Android targets (ring, zstd and the like compile C), and JDK 17 for Gradle.
SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}
NDK=${ANDROID_NDK_HOME:-$SDK/ndk/27.1.12297006}
API=${QUIET_ANDROID_API:-29}
host=$(ls "$NDK/toolchains/llvm/prebuilt" | head -1)
bin=$NDK/toolchains/llvm/prebuilt/$host/bin
export ANDROID_HOME=$SDK ANDROID_NDK_HOME=$NDK
for t in aarch64-linux-android x86_64-linux-android; do
  T=${(U)t//-/_}
  export CARGO_TARGET_${T}_LINKER=$bin/$t$API-clang
  export CC_${t//-/_}=$bin/$t$API-clang CXX_${t//-/_}=$bin/$t$API-clang++ AR_${t//-/_}=$bin/llvm-ar RANLIB_${t//-/_}=$bin/llvm-ranlib
done
export READELF=$bin/llvm-readelf STRIP_ANDROID=$bin/llvm-strip
if [[ $(uname) == Darwin && -z $JAVA_HOME ]]; then export JAVA_HOME=$(/usr/libexec/java_home -v 17 2>/dev/null); fi

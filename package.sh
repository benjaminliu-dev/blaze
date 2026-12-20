cargo +nightly build --release -Z build-std=core,alloc,panic_abort --target thumbv7a-vex-v5
cargo +nightly build --release -Z build-std=core,alloc,panic_abort
make -C hardware
mkdir package
mkdir package/$(uname -m)
mkdir package/thumbv7a-vex-v5
cp target/thumbv7a-vex-v5/release/libblaze.a package/thumbv7a-vex-v5/libblaze.a
cp target/release/libblaze.a package/$(uname -m)/libblaze.a
cp target/blaze-bindings.hpp package/blaze-bindings.h
cp hardware/libmapv5-local.a package/$(uname -m)/libmapv5.a
cp hardware/libmapv5-embedded.a package/thumbv7a-vex-v5/libmapv5.a
cp hardware/mapv5.hpp package/mapv5.hpp
zip "package-$1.zip" -r package
rm -rf package
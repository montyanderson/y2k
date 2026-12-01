#!/usr/bin/env bash
# Run in the pinned Debian Rust container. FFmpeg supplies target headers and link libraries;
# playback on the Y2 uses the platform's installed FFmpeg build and codec configuration.
set -euo pipefail
dpkg --add-architecture armhf
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
    gcc-arm-linux-gnueabihf libc6-dev-armhf-cross pkg-config \
    libblkid-dev:armhf libasound2-dev:armhf libdbus-1-dev:armhf libsqlite3-dev:armhf libdrm-dev:armhf \
    libgbm-dev:armhf libegl-dev:armhf libgles-dev:armhf
rustup target add armv7-unknown-linux-gnueabihf
version=$(cat FFMPEG_VERSION)
tar -xJf "/inputs/ffmpeg-$version.tar.xz" -C /tmp
(
    cd "/tmp/ffmpeg-$version"
    ./configure --prefix=/tmp/y2-ffmpeg --arch=arm --cpu=cortex-a7 --target-os=linux \
        --cross-prefix=arm-linux-gnueabihf- --enable-cross-compile --enable-shared --disable-static \
        --disable-everything --disable-autodetect --disable-doc --disable-programs --disable-network
    make -j"$(nproc)"
    make install
)
export CARGO_TARGET_DIR=/tmp/y2-target
bash tools/release/build-player.sh /output /tmp/y2-ffmpeg "$1"

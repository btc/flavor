#!/bin/sh

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

export PATH="$HOME/.cargo/bin:$PATH"

brew install \
    git-lfs \
    protobuf \
    swift-protobuf

git lfs install
git lfs pull



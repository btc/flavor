#!/bin/sh

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -y

brew install \
    git-lfs \
    protobuf \
    swift-protobuf

git lfs install
git lfs pull

./ci_pre_xcodebuild.sh

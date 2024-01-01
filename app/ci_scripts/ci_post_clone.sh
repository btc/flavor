#!/bin/sh

brew install \
    git-lfs \
    protobuf \
    rust \
    swift-protobuf

# FIXME remove
export PATH="$(brew --prefix rust)/bin:$PATH"
which cargo

git lfs install
git lfs pull

./ci_pre_xcodebuild.sh

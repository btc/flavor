#!/bin/sh

brew install \
    rust \
    git-lfs \
    protobuf \
    swift-protobuf

git lfs install
git lfs pull

./ci_scripts/ci_pre_xcodebuild.sh

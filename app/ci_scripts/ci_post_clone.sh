#!/bin/sh

brew install \
    git-lfs \
    protobuf \
    rust \
    swift-protobuf

# FIXME remove
export PATH="$(brew --prefix rust)/bin:$PATH"
echo $(which cargo)

git lfs install
git lfs pull

make generate

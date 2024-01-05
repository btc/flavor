#!/bin/sh


curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y


export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v rustc &> /dev/null; then
    echo "Rust installation failed"
    exit 1
fi


echo "Rust installed at: $(which rustc)"
export PATH="$(brew --prefix rust)/bin:$PATH"
if ! command -v cargo &> /dev/null; then
    echo "Cargo not found in path"
    exit 1
fi

echo "Cargo found at: $(which cargo)"


brew install \
    git-lfs \
    protobuf \
    swift-protobuf

git lfs install
git lfs pull

defaults delete com.apple.dt.Xcode IDEPackageOnlyUseVersionsFromResolvedFile
defaults delete com.apple.dt.Xcode IDEDisableAutomaticPackageResolution


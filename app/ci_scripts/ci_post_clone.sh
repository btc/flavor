#!/bin/sh


xcode-select --install

brew install rust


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

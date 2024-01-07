#!/bin/sh

# if env var is set, then cd to that directory before running make
if [ -n "$CI_PRIMARY_REPOSITORY_PATH" ]; then
    cd $CI_PRIMARY_REPOSITORY_PATH/flavor
fi

if [ "$(basename "$PWD")" = "flavor" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
    echo "Cargo found at: $(which cargo)"
    make generate
else
    echo "Not in the 'flavor' directory, can't run 'make generate'"
    echo "$(pwd)"
    echo $(ls)
    echo $CI_PRIMARY_REPOSITORY_PATH
    exit 1
fi

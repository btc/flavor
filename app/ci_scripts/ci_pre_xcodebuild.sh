#!/bin/sh

# if env var is set, then cd to that directory before running make
if [ -n "$CI_PRIMARY_REPOSITORY_PATH" ]; then
    cd $CI_PRIMARY_REPOSITORY_PATH
    echo $(ls)
fi

export PATH="$HOME/.cargo/bin:$PATH"

make generate

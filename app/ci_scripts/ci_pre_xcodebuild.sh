#!/bin/sh

# if env var is set, then cd to that directory before running make
if [ -n "$CI_PRIMARY_REPOSITORY_PATH" ]; then
    cd $CI_PRIMARY_REPOSITORY_PATH
fi

# FIXME remove
export PATH="$(brew --prefix rust)/bin:$PATH"

which cargo

make generate

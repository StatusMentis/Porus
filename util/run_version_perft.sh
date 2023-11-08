#!/bin/bash

WORKING_BRANCH=$(git branch --show-current)
if [ $# -eq 1 ]; then
    TARGET_COMMIT=$1
    git stash
    git checkout $TARGET_COMMIT
fi

cargo run --bin perft --release

if [ $# -eq 1 ]; then
    git checkout $WORKING_BRANCH
    git stash pop
fi

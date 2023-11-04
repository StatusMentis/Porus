#!/bin/bash

WORKING_BRANCH=$(git branch --show-current)
if [ $# -eq 2 ]; then
    TARGET_COMMIT=$2
    git stash
    git checkout $TARGET_COMMIT
fi

cargo build --bin uci --release
sudo rm -rf "/usr/local/bin/$1"
SOURCE_ROOT=$(dirname $(readlink -f $0))
sudo cp -r $SOURCE_ROOT/../target/release "/usr/local/bin/$1"

if [ $# -eq 2 ]; then
    git checkout $WORKING_BRANCH
    git stash pop
fi

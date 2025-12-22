#!/bin/bash

set -e

if [ -z "$1" ]; then
    echo "Usage: ./init.sh <day-name>"
    echo "Example: ./init.sh day-2"
    exit 1
fi

DAY_NAME="$1"

if [ -d "$DAY_NAME" ]; then
    echo "Error: Directory '$DAY_NAME' already exists"
    exit 1
fi

echo "Creating new Advent of Code project: $DAY_NAME"

# Create new cargo project (without git init)
cargo new "$DAY_NAME" --vcs none

# Create PUZZLE.md
touch "$DAY_NAME/PUZZLE.md"
echo "Created $DAY_NAME/PUZZLE.md"

# Create input directory and part_1.txt
mkdir -p "$DAY_NAME/input"
touch "$DAY_NAME/input/part_1.txt"
echo "Created $DAY_NAME/input/part_1.txt"

echo "✓ Successfully initialized $DAY_NAME"

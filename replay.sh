#!/bin/bash

FILE=${1:-test_data/sample.log}

while IFS= read -r line; do
  echo "$line"
  sleep 0.0$((RANDOM % 9 + 1))
done < "$FILE"

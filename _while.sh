#!/bin/bash
set -eux
while [ 1 ]; do
  just listen &
  echo $! > ~/.clops.pid
  wait $! || true
  sleep 10
done

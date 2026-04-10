#!/bin/bash
set -eux
while [ 1 ]; do
  cargo run -- listen -v --force-socket &
  echo $! >~/.clops.pid
  wait $! || true
  sleep 10
done

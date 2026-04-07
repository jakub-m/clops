#!/bin/bash
set -eux
while [ 1 ]; do
  just listen || true
  sleep 10
done

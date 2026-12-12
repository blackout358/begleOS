#!/bin/bash

qemu-system-x86_64 \
  -drive format=raw,file=fat:rw:esp \
  -bios /usr/share/edk2-ovmf/x64/OVMF.4m.fd \
  -serial stdio

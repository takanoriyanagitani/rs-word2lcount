#!/bin/sh

wsm=./word2lcount.wasm

echo hello | wasmtime run "${wsm}"

#!/bin/bash
set -e

echo "Building program....."
anchor build

echo "Deploying program....."
anchor deploy

echo "Done."
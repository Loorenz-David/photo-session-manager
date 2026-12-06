#!/bin/zsh
# Runs the style call on every prepared photo, 4 at a time. Key read once from the app's Keychain entry.
set -uo pipefail
L=${0:A:h}; TAG=${1:-v1}
export OPENAI_API_KEY=$(security find-generic-password -s com.loorenz.sessionmanager.camera -a research-model-key -w) || { echo "no key"; exit 1; }
ls $L/in/*.png | grep -v '_ext_' | xargs -n1 basename | sed 's/\.png$//' | xargs -P 4 -I{} $L/style.sh {} $TAG

#!/usr/bin/env bash
# Source this file to activate the Python environment and locate UVM:
#   source verification/env.sh

_verif_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [ -f "$_verif_root/.venv/bin/activate" ]; then
    # shellcheck disable=SC1091
    source "$_verif_root/.venv/bin/activate"
fi

export UVM_HOME="${UVM_HOME:-$HOME/.local/share/uvm/uvm-1800.2-2020.3.2/src}"

unset _verif_root

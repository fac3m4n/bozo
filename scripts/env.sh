# Source this: `. scripts/env.sh`. Puts the workspace's boxd, vx and virtax-install first on PATH.
_root=$(git rev-parse --show-toplevel) && export PATH="$_root/.local/bin:$PATH"
unset _root

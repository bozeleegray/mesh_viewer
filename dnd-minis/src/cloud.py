"""Figures and buildings are not built in Claude's cloud sessions (#2173): it takes too much of their computing time.
The build programs call `no_builds()` first. On any other computer it does nothing."""
import os
import sys


def no_builds():
    if os.environ.get("CLAUDE_CODE_REMOTE") == "true":  # set in every Claude cloud session
        sys.exit("Models are not built in Claude cloud sessions; see \"No builds in the cloud\" in CLAUDE.md. "
                 "Check Rust with `cargo check -p dnd-models` and list the open build checks in the pull request.")

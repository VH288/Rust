# Validate a required name

Start with [app_config](../src/bin/app_config.rs). Extend the file format with a required, nonempty string field `name` whenever a config file is supplied. Make three scratch copies of the [version 1 fixture](../fixtures/config.json): one with `name` set to `"Study app"`, one with `name` set to `""`, and one with `name` omitted.

**Finish:** Run all three files with `--port 9000`. Only the first should print `port=9000`; the other two should explain the problem on stderr, exit nonzero, and leave stdout empty. With no config file, verify the original default still works.

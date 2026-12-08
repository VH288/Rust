# Predict precedence cases

Start with [app_config](../src/bin/app_config.rs) and run it from the workspace root. Before each run, predict stdout and the `source` field on stderr: no flags; `--config` with the [version 1 fixture](../fixtures/config.json); then the same file with `--port 9000` placed first. Repeat the last invocation with the [version 2 fixture](../fixtures/unsupported.json).

**Finish:** Compare the first three runs with your predictions. For the last run, verify a nonzero status, a version diagnostic on stderr, and no stdout. Explain why the same CLI override does not rescue that file.

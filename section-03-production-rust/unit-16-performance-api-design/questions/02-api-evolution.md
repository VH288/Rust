# Plan a public API change

A crate at version `1.4.0` exposes `labels(&self) -> Vec<String>`. You want callers to process labels one at a time, so you consider replacing it with `labels(&self) -> impl Iterator<Item = String>`. Decide whether the replacement breaks existing callers and propose a migration under SemVer.

**Finish:** Show what happens to a caller that indexes the result. List the public signatures and version numbers at each step of your proposed migration, and identify when, if ever, existing callers must change their code.

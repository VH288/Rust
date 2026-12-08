# Compare the macro with a function

Start with the two pairs in [table_assertions](../src/bin/table_assertions.rs). Compare the macro invocation with a call to `fn assert_trimmed(cases: &[(&str, &str)])` that would check the same pairs. Write the function call, not the function body.

**Finish:** Point to the syntax the macro saves at the call site, explain where repetition lives in each version, and choose which version you would use if the caller already had a slice of cases.

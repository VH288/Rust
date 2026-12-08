# Bounded guesses

Starting file: [`guessing_game.rs`](../src/bin/guessing_game.rs). Change the program so it accepts at most three valid integer guesses toward the fixed target 42. An invalid line prints `invalid guess` and does not use an attempt. Stop after a correct guess or after three valid guesses; ignore any later input.

Check with input `oops`, `20`, `80`, `42`, `10`: expect `invalid guess`, `too low`, and `too high`, with no output for `42` or `10`, because the three valid attempts were already used. Also check that `oops` followed by `42` reports `invalid guess` then `correct`.

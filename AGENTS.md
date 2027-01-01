# Working on Spooky

- `vendor/tinyasr` is an unmodified upstream copy. Never edit it; to update, replace it at a new commit and change `UPSTREAM`.
- The engine already does VAD, streaming, second pass and punctuation. Read `vendor/tinyasr/include/tinyasr.h` before writing speech code.
- After cloning, run `git config core.hooksPath .githooks`. The hooks run the same checks as CI before each push and reject attribution lines.
- After touching audio, models or recognition: `cargo test -- --include-ignored` (downloads a 33 MB model once).
- When a review finds a mistake that could recur, turn it into a lint, type or test, not a line in this file.

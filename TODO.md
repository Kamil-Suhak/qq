# qq — TODO

## Polish
- Comment out unused `-e/--effort` and `-r/--reply` flags in `src/main.rs` until implemented
- Validate `question` + `stdin` before `GeminiClient::from_env()` in `src/main.rs`
- Replace placeholder model IDs in `src/models.rs` with real API model IDs
- Cap piped `stdin` size via `Read::take()`

## Next Milestones
- **SSE Streaming**: switch to `:streamGenerateContent?alt=sse`, read lines via `BufReader`, flush deltas to `stdout`
- **Structured Errors & Output**: custom `QqError` enum + `PromptOutput` (`usageMetadata`, latency, `-v/--verbose`)
- **File Context (`-f`)**: attach files with `path:start-end` line slicing, binary/size guards, `<file>` XML tags
- **`pty-ring` Integration (`-l`)**: optional recent terminal command context
- **Ephemeral Follow-ups (`-r`)**: multi-turn `contents` (`user`/`model` roles) backed by `$XDG_RUNTIME_DIR/qq/` with TTL & turn cap
- **Terminal Polish**: TTY-aware formatting (`stdout().is_terminal()`), `--dry-run`, `-s/--search`, `-t/--think`, `--promote`

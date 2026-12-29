# qq — TODO

## Polish
- Comment out unused `-e/--effort` and `-r/--reply` flags in `src/main.rs` until implemented
- Validate `question` + `stdin` before `GeminiClient::from_env()` in `src/main.rs`
- Cap piped `stdin` size via `Read::take()`

## Next Milestones
- **SSE Streaming**: switch to `:streamGenerateContent?alt=sse`, read lines via `BufReader`, flush deltas to `stdout`
- **Structured Errors & Output**: custom `QqError` enum + `PromptOutput` (`usageMetadata`, latency, `-v/--verbose`)
- **File Context (`-f`)**: attach files with `path:start-end` line slicing, binary/size guards, `<file>` XML tags
- **`pty-ring` Integration (`-l`)**: optional recent terminal command context
- **Ephemeral Follow-ups (`-r`)**: multi-turn `contents` (`user`/`model` roles) backed by `$XDG_RUNTIME_DIR/qq/` with TTL & turn cap
- **Terminal Polish**: TTY-aware formatting (`stdout().is_terminal()`), `--dry-run`, `-s/--search`, `-t/--think`, `--promote`

## Future: Multi-Provider, Local AI & Evals
- **`openai_compat.rs` + `provider.rs`**: single `/v1/chat/completions` client parameterized by `(base_url, api_key: Option<String>)` covering local (`llama-server`, `ollama`), OpenRouter, OpenAI, Groq, etc.; keep `gemini.rs` native for Gemini-specific features (`-s` search grounding, thinking budget, AI Studio)
- **Local Model Benchmark**: head-to-head on i5-1235U / 16 GB RAM (Q4_K_M, thinking off by default): `Gemma 4 E4B` (PLE, Gemini prompt parity) vs. `Qwen 3.5 4B` (Gated DeltaNet, faster CPU / smaller KV cache / stronger coding)
- **2-Part Automated Eval Suite**: deterministic assertions (no markdown, conciseness, injection resistance, latency/TTFT) + LLM-as-a-judge (correctness, hallucination, blind A/B comparing `qq` vs. raw API, `agy -p`, `ask`, and local models)

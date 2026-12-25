Question to answer here, asked on 2026-12-24: "are we making cli for the ai agents or not so they can use our program better. or we making mcp"

**What exists:** the rejected app has both, `mcp` and `call <request> [json]`, on one table of requests (`crates/backend/src/main.rs`). `call` takes raw JSON and was made as a way in, not designed as a command line that an agent finds its way around in by itself.

**Recommendation:** both, from one definition, so that they can never differ.
- Command line first: every agent that has a shell can use it, and so can a person, a script and a build server.
- MCP as a thin layer on top, for agents that have no shell or need typed tools.
- The same rights through both. What an agent may not do is refused by the program, not by the way in.

**Not proven yet, to be measured:** which of the two agents use with fewer mistakes and fewer tokens. Test: the same ten tasks through each, with the same model, counting tokens, failed calls and finished tasks.

fix(helpers): leave the calls of a model that refused out of tool_uses()

`tool_uses()` now returns only the calls after the last `fallback` block. The result is the same as before for messages without one.

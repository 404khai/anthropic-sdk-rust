fix(helpers): keep the request ID on a streamed message that is still in progress

`message_so_far()` on a message stream now returns a message with its `request_id()` and `request_workspace_id()`, also after the stream broke off. Before, only the message from `final_message()` had them. `OutputError::Incomplete` now has a `request_id` too. Its message shows the ID, and `Error::request_id()` returns it.

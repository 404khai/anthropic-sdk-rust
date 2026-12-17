fix(client): return the kind Conflict for memory conflicts reported in a stream

`kind()` is now `ApiErrorKind::Conflict`, and `is_client_error()` is `true`, for a `memory_path_conflict_error` or a `memory_precondition_failed_error` inside a successful response, such as an error event in a stream. Neither becomes retryable.

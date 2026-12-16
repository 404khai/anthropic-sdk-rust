feat(errors)!: keep details only for the error codes that have any

`ErrorDetails` no longer has a variant for an error code that comes without data, and the types of those variants, such as `AlreadyMemberErrorDetails`, are gone. For such a code, `details()` returns `ErrorDetails::Unknown`. Match on `error_code()` instead, which still returns a variant of `ErrorCode` for each of them, such as `ErrorCode::AlreadyMember`.


If neither `ANTHROPIC_API_KEY` nor `ANTHROPIC_AUTH_TOKEN` is set, `build` uses the first of the
following credentials that it finds:

1. The [profile](Self::profile) named by `ANTHROPIC_PROFILE`.
2. A [workload identity](crate::credentials::WorkloadIdentity), if `ANTHROPIC_FEDERATION_RULE_ID`,
   `ANTHROPIC_ORGANIZATION_ID` and either `ANTHROPIC_IDENTITY_TOKEN_FILE` or
   `ANTHROPIC_IDENTITY_TOKEN` are set. `ANTHROPIC_SERVICE_ACCOUNT_ID` and `ANTHROPIC_WORKSPACE_ID`
   are sent if set.
3. The [active profile](crate::credentials::profiles::ConfigDir::active_profile), for which
   `ant auth login` saves your login by default (`ant` is Anthropic's command-line tool).

`build` reads profiles with blocking I/O. If the profile of step 1 cannot be used, it returns
[`ConfigError::Credentials`](crate::error::ConfigError::Credentials). Other problems, such as
missing variables for step 2 when there is no active profile, fail the requests that need a token.

This search is skipped if a credential is set on the builder. It is also skipped if
`authorization`, `api-key` or `x-api-key` is set with [`default_header`](Self::default_header) or
in `ANTHROPIC_CUSTOM_HEADERS`. The base URL of a profile is then not used either.

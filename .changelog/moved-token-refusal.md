fix(client): replace a rejected token that a middleware moved or removed

After a 401 response, the client now gets a new access token even if a middleware moved the old one to another header or removed it, and resends the request if that is safe. To send no token, use `Call::remove_header` instead of a middleware.

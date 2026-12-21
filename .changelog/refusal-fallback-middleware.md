feat(helpers): add a middleware that sends refused requests to fallback models

`anthropic::beta::BetaRefusalFallbackMiddleware` handles `client.beta().messages()`, streamed or not. When a model refuses, it sends the request to the next model of your list, and the message gets a `fallback` block for each change of model, as with the API's own `fallbacks` param. Pass a `BetaFallbackState` with `Call::extension` to keep a conversation on the model that accepted.

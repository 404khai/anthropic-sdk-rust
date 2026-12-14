// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// The output and exit code of Python code that Claude ran with the code execution tool, with standard
/// output in encrypted form.
///
/// The API returns this block in place of `code_execution_result` when the code called the web search tool.
///
/// See the [programmatic tool calling guide](https://platform.claude.com/docs/en/agents-and-tools/tool-use/programmatic-tool-calling)
/// to learn more about programmatic tool calling.
///
/// On the wire: a JSON object with `"type": "encrypted_code_execution_result"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "encrypted_code_execution_result")]
#[non_exhaustive]
pub struct BetaEncryptedCodeExecutionResultBlock {
    /// The `content` field.
    #[wire(lazy)]
    pub content: Vec<BetaCodeExecutionOutputBlock>,
    /// The `encrypted_stdout` field.
    pub encrypted_stdout: String,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    pub(crate) rest: Rest,
}

/// The output and exit code of Python code that Claude ran with the code execution tool, with standard
/// output in encrypted form, sent back in a later request.
///
/// On the wire: a JSON object with `"type": "encrypted_code_execution_result"`.
#[derive(Clone, Object)]
#[wire(request, tag = "encrypted_code_execution_result")]
#[non_exhaustive]
pub struct BetaEncryptedCodeExecutionResultBlockParam {
    /// The `content` field.
    pub content: Vec<BetaCodeExecutionOutputBlockParam>,
    /// The `encrypted_stdout` field.
    pub encrypted_stdout: String,
    /// The `return_code` field.
    pub return_code: i64,
    /// The `stderr` field.
    pub stderr: String,
    pub(crate) rest: Rest,
}

impl BetaEncryptedCodeExecutionResultBlockParam {
    /// Appends to [`content`](field@Self::content).
    #[must_use]
    pub fn add_content(mut self, value: impl Into<BetaCodeExecutionOutputBlockParam>) -> Self {
        self.content.push(value.into());
        self
    }
}

/// A builder for [`BetaEncryptedCodeExecutionResultBlockParam`].
/// Its type parameter records which required fields are set.
///
/// Required fields:
/// - `content`
/// - `encrypted_stdout`
/// - `return_code`
/// - `stderr`
#[must_use]
pub struct BetaEncryptedCodeExecutionResultBlockParamBuilder<_S>(
    BetaEncryptedCodeExecutionResultBlockParam,
    PhantomData<fn() -> _S>,
);

// These types put the names of the fields into the compiler's errors. Callers cannot name them.
#[allow(non_camel_case_types, unreachable_pub)]
const _: () = {
    #[derive(Debug)]
    pub enum content {}

    #[derive(Debug)]
    pub enum encrypted_stdout {}

    #[derive(Debug)]
    pub enum return_code {}

    #[derive(Debug)]
    pub enum stderr {}

    impl BetaEncryptedCodeExecutionResultBlockParam {
        /// Creates a builder that sets each field by name.
        /// [`build`](BetaEncryptedCodeExecutionResultBlockParamBuilder::build)
        /// compiles only after all required fields are set.
        #[inline]
        pub fn builder() -> BetaEncryptedCodeExecutionResultBlockParamBuilder<(
            Unset<content>,
            Unset<encrypted_stdout>,
            Unset<return_code>,
            Unset<stderr>,
        )> {
            let blank = Self {
                content: Wire::empty(),
                encrypted_stdout: Wire::empty(),
                return_code: Wire::empty(),
                stderr: Wire::empty(),
                rest: Rest::NONE,
            };
            BetaEncryptedCodeExecutionResultBlockParamBuilder(blank, PhantomData)
        }
    }
};

impl<_S1, _S2, _S3, _S4> BetaEncryptedCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, _S4)> {
    /// Sets [`content`](field@BetaEncryptedCodeExecutionResultBlockParam::content).
    #[inline]
    pub fn content(
        mut self,
        value: impl IntoIterator<Item = BetaCodeExecutionOutputBlockParam>,
    ) -> BetaEncryptedCodeExecutionResultBlockParamBuilder<(Set, _S2, _S3, _S4)> {
        self.0.content = value.into_iter().collect();
        BetaEncryptedCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`encrypted_stdout`](field@BetaEncryptedCodeExecutionResultBlockParam::encrypted_stdout).
    #[inline]
    pub fn encrypted_stdout(
        mut self,
        value: impl Into<String>,
    ) -> BetaEncryptedCodeExecutionResultBlockParamBuilder<(_S1, Set, _S3, _S4)> {
        self.0.encrypted_stdout = value.into();
        BetaEncryptedCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`return_code`](field@BetaEncryptedCodeExecutionResultBlockParam::return_code).
    #[inline]
    pub fn return_code(
        mut self,
        value: i64,
    ) -> BetaEncryptedCodeExecutionResultBlockParamBuilder<(_S1, _S2, Set, _S4)> {
        self.0.return_code = value;
        BetaEncryptedCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Sets [`stderr`](field@BetaEncryptedCodeExecutionResultBlockParam::stderr).
    #[inline]
    pub fn stderr(
        mut self,
        value: impl Into<String>,
    ) -> BetaEncryptedCodeExecutionResultBlockParamBuilder<(_S1, _S2, _S3, Set)> {
        self.0.stderr = value.into();
        BetaEncryptedCodeExecutionResultBlockParamBuilder(self.0, PhantomData)
    }

    /// Builds the value. This compiles only after all required fields are set.
    #[inline]
    #[must_use]
    pub fn build(self) -> BetaEncryptedCodeExecutionResultBlockParam
    where
        _S1: IsSet,
        _S2: IsSet,
        _S3: IsSet,
        _S4: IsSet,
    {
        self.0
    }
}

impl<_S> BetaEncryptedCodeExecutionResultBlockParamBuilder<_S> {
    /// Sets a field by its JSON name, as [`BetaEncryptedCodeExecutionResultBlockParam::extra_field`] does.
    /// It does not count as setting a required field.
    pub fn extra_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.0 = self.0.extra_field(name, value);
        self
    }
}

impl<_S> std::clone::Clone for BetaEncryptedCodeExecutionResultBlockParamBuilder<_S> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<_S> std::fmt::Debug for BetaEncryptedCodeExecutionResultBlockParamBuilder<_S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BetaEncryptedCodeExecutionResultBlockParamBuilder")
            .field(&self.0)
            .finish()
    }
}

/// Copies the fields that both types have, plus any fields that this version of the SDK does not know.
impl From<BetaEncryptedCodeExecutionResultBlock> for BetaEncryptedCodeExecutionResultBlockParam {
    #[inline]
    fn from(value: BetaEncryptedCodeExecutionResultBlock) -> Self {
        crate::wire::promote_unknown_fields(Self {
            content: value.content.into_iter().map(Into::into).collect(),
            encrypted_stdout: value.encrypted_stdout,
            return_code: value.return_code,
            stderr: value.stderr,
            rest: value
                .rest
                .convert(BetaEncryptedCodeExecutionResultBlock::SHAPE, Self::SHAPE),
        })
    }
}
